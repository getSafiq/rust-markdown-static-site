use crate::config::SiteConfig;
use crate::error::Result;
use crate::frontmatter::{parse_front_matter, slugify};
use crate::markdown::{render_markdown, TocItem};
use crate::rss::{generate_rss, generate_sitemap};
use crate::template::load_templates;
use chrono::NaiveDate;
use serde::Serialize;
use std::collections::BTreeMap;
use std::path::Path;
use std::time::Instant;
use tera::Context;
use tracing::info;
use walkdir::WalkDir;

const LIVERELOAD_SCRIPT: &str = r#"<script>
(function() {
  var proto = location.protocol === "https:" ? "wss://" : "ws://";
  var ws = new WebSocket(proto + location.host + "/__livereload");
  ws.onmessage = function(ev) { if (ev.data === "reload") location.reload(); };
})();
</script>
</body>"#;

/// Materialized post ready for Tera templates and RSS generation.
#[derive(Debug, Clone, Serialize)]
pub struct Post {
    pub title: String,
    pub slug: String,
    pub date: Option<NaiveDate>,
    pub tags: Vec<String>,
    pub draft: bool,
    pub summary: Option<String>,
    pub html: String,
    pub toc: Vec<TocItem>,
    pub word_count: usize,
    pub reading_time_mins: usize,
    pub template: String,
}

#[derive(Serialize)]
struct SearchEntry<'a> {
    title: &'a str,
    slug: &'a str,
    tags: &'a [String],
    summary: Option<&'a str>,
}

/// Summary returned after a full static site build.
#[derive(Debug, Clone)]
pub struct BuildReport {
    pub posts_built: usize,
    pub tags_built: usize,
    pub static_files_copied: usize,
    pub elapsed_ms: u128,
}

/// Build the complete static site into site.output_dir.
pub fn build_site(root: &Path, site: &SiteConfig, live_reload: bool) -> Result<BuildReport> {
    let t0 = Instant::now();
    let content_dir = root.join(&site.content_dir);
    let templates_dir = root.join(&site.templates_dir);
    let static_dir = root.join(&site.static_dir);
    let output_dir = root.join(&site.output_dir);

    if output_dir.exists() {
        std::fs::remove_dir_all(&output_dir)?;
    }
    std::fs::create_dir_all(&output_dir)?;

    let tera = load_templates(&templates_dir)?;

    let mut posts = Vec::new();
    if content_dir.exists() {
        for entry in WalkDir::new(&content_dir)
            .into_iter()
            .filter_map(|e| e.ok())
        {
            if !entry.file_type().is_file() {
                continue;
            }
            if entry.path().extension().and_then(|s| s.to_str()) != Some("md") {
                continue;
            }
            let raw = std::fs::read_to_string(entry.path())?;
            let stem = entry
                .path()
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("post");
            let (fm, body) = parse_front_matter(&raw, &entry.path().display().to_string())?;
            if fm.draft && !site.include_drafts {
                continue;
            }
            let rendered = render_markdown(&body);
            let slug = fm.slug.unwrap_or_else(|| slugify(stem));
            posts.push(Post {
                title: fm.title,
                slug,
                date: fm.date,
                tags: fm.tags.into_iter().map(|t| slugify(&t)).collect(),
                draft: fm.draft,
                summary: fm.summary,
                html: rendered.html,
                toc: rendered.toc,
                word_count: rendered.word_count,
                reading_time_mins: rendered.reading_time_mins,
                template: fm.template.unwrap_or_else(|| "post.html".to_string()),
            });
        }
    }

    // Sort newest first, then by title
    posts.sort_by(|a, b| b.date.cmp(&a.date).then_with(|| a.title.cmp(&b.title)));

    // Render individual post pages
    let mut tag_map: BTreeMap<String, Vec<Post>> = BTreeMap::new();
    for post in &posts {
        let mut ctx = Context::new();
        ctx.insert("site", site);
        ctx.insert("post", post);
        let html = inject_reload(tera.render(&post.template, &ctx)?, live_reload);
        let post_dir = output_dir.join("posts").join(&post.slug);
        std::fs::create_dir_all(&post_dir)?;
        std::fs::write(post_dir.join("index.html"), html)?;

        for tag in &post.tags {
            tag_map.entry(tag.clone()).or_default().push(post.clone());
        }
    }

    // Render tag archive pages
    let tag_names: Vec<String> = tag_map.keys().cloned().collect();
    for (tag, tag_posts) in &tag_map {
        let mut ctx = Context::new();
        ctx.insert("site", site);
        ctx.insert("tag", tag);
        ctx.insert("posts", tag_posts);
        let html = inject_reload(tera.render("tag.html", &ctx)?, live_reload);
        let tag_dir = output_dir.join("tags").join(tag);
        std::fs::create_dir_all(&tag_dir)?;
        std::fs::write(tag_dir.join("index.html"), html)?;
    }

    // Render homepage
    let mut idx_ctx = Context::new();
    idx_ctx.insert("site", site);
    idx_ctx.insert("posts", &posts);
    let idx_html = inject_reload(tera.render("index.html", &idx_ctx)?, live_reload);
    std::fs::write(output_dir.join("index.html"), idx_html)?;

    // Reuse the homepage order and draft selection without copying rendered content.
    let index: Vec<_> = posts
        .iter()
        .map(|post| SearchEntry {
            title: &post.title,
            slug: &post.slug,
            tags: &post.tags,
            summary: post.summary.as_deref(),
        })
        .collect();
    std::fs::write(
        output_dir.join("search-index.json"),
        serde_json::to_vec(&index).map_err(std::io::Error::other)?,
    )?;

    // Generate RSS 2.0 and sitemap.xml
    std::fs::write(output_dir.join("rss.xml"), generate_rss(site, &posts))?;
    std::fs::write(
        output_dir.join("sitemap.xml"),
        generate_sitemap(site, &posts, &tag_names),
    )?;

    // Copy static assets
    let mut static_copied = 0usize;
    if static_dir.exists() {
        for entry in WalkDir::new(&static_dir).into_iter().filter_map(|e| e.ok()) {
            if entry.file_type().is_file() {
                let rel = entry.path().strip_prefix(&static_dir).unwrap();
                let dest = output_dir.join(rel);
                if let Some(parent) = dest.parent() {
                    std::fs::create_dir_all(parent)?;
                }
                std::fs::copy(entry.path(), dest)?;
                static_copied += 1;
            }
        }
    }

    let report = BuildReport {
        posts_built: posts.len(),
        tags_built: tag_names.len(),
        static_files_copied: static_copied,
        elapsed_ms: t0.elapsed().as_millis(),
    };
    info!(
        posts = report.posts_built,
        tags = report.tags_built,
        static_files = report.static_files_copied,
        elapsed_ms = report.elapsed_ms,
        "site build complete"
    );
    Ok(report)
}

fn inject_reload(html: String, live_reload: bool) -> String {
    if live_reload && html.contains("</body>") {
        html.replacen("</body>", LIVERELOAD_SCRIPT, 1)
    } else {
        html
    }
}
