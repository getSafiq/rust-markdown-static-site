use rust_markdown_static_site::builder::build_site;
use rust_markdown_static_site::config::SiteConfig;
use rust_markdown_static_site::scaffold::{init_site, new_post};
use rust_markdown_static_site::server::build_dev_router;
use tempfile::tempdir;
use tokio::net::TcpListener;
use tokio::sync::broadcast;

#[test]
fn init_build_drafts_tags_rss_and_sitemap() {
    let dir = tempdir().unwrap();
    init_site(dir.path()).unwrap();
    let draft_path = new_post(dir.path(), "Upcoming Draft Post").unwrap();
    assert!(draft_path.exists());

    // Default build excludes draft
    let cfg = SiteConfig::load(dir.path()).unwrap();
    let report = build_site(dir.path(), &cfg, false).unwrap();
    assert_eq!(report.posts_built, 1);
    assert_eq!(report.tags_built, 3);
    assert_eq!(report.static_files_copied, 1);

    let out = dir.path().join("public");
    assert!(out.join("index.html").exists());
    assert!(out.join("posts/welcome/index.html").exists());
    assert!(out.join("tags/rust/index.html").exists());
    assert!(out.join("style.css").exists());

    let rss = std::fs::read_to_string(out.join("rss.xml")).unwrap();
    assert!(rss.contains("<rss version=\"2.0\">"));
    assert!(rss.contains("Welcome to mdsite"));

    let sitemap = std::fs::read_to_string(out.join("sitemap.xml")).unwrap();
    assert!(sitemap.contains("https://example.com/posts/welcome/"));

    // Build with include_drafts = true + live reload injection
    let mut cfg_drafts = cfg;
    cfg_drafts.include_drafts = true;
    let report2 = build_site(dir.path(), &cfg_drafts, true).unwrap();
    assert_eq!(report2.posts_built, 2);
    let idx = std::fs::read_to_string(out.join("index.html")).unwrap();
    assert!(idx.contains("/__livereload"));
}

#[test]
fn search_index_respects_draft_selection() {
    let dir = tempdir().unwrap();
    init_site(dir.path()).unwrap();
    new_post(dir.path(), "Upcoming Draft Post").unwrap();
    let mut cfg = SiteConfig::load(dir.path()).unwrap();
    cfg.output_dir = "output".into();
    let index = dir.path().join("output/search-index.json");
    let read_index = || {
        serde_json::from_slice::<Vec<serde_json::Value>>(&std::fs::read(&index).unwrap()).unwrap()
    };

    build_site(dir.path(), &cfg, false).unwrap();
    let published = read_index();
    assert_eq!(published.len(), 1);
    assert_eq!(
        published[0],
        serde_json::json!({
            "title": "Welcome to mdsite",
            "slug": "welcome",
            "tags": ["rust", "static-site", "markdown"],
            "summary": "A quick tour of front matter, GFM tables, automatic TOC, and live reload."
        })
    );

    cfg.include_drafts = true;
    build_site(dir.path(), &cfg, false).unwrap();
    let preview = read_index();
    assert_eq!(preview.len(), 2);
    assert!(preview
        .iter()
        .any(|entry| entry["slug"] == "upcoming-draft-post"));

    cfg.include_drafts = false;
    build_site(dir.path(), &cfg, false).unwrap();
    assert_eq!(read_index(), published);
}

#[tokio::test]
async fn dev_server_serves_built_pages() {
    let dir = tempdir().unwrap();
    init_site(dir.path()).unwrap();
    let cfg = SiteConfig::load(dir.path()).unwrap();
    build_site(dir.path(), &cfg, true).unwrap();

    let (tx, _) = broadcast::channel(8);
    let app = build_dev_router(&dir.path().join("public"), tx);
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        axum::serve(listener, app).await.unwrap();
    });

    let body = reqwest::get(format!("http://{addr}/"))
        .await
        .unwrap()
        .text()
        .await
        .unwrap();
    assert!(body.contains("Welcome to mdsite"));
    assert!(body.contains("/__livereload"));
}
