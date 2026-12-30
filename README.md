# rust-markdown-static-site

[![CI](https://github.com/getSafiq/rust-markdown-static-site/actions/workflows/ci.yml/badge.svg)](https://github.com/getSafiq/rust-markdown-static-site/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/Rust-2021-orange.svg)](https://www.rust-lang.org/)

A fast, zero-dependency static site generator (`mdsite`) built in Rust. Converts Markdown with YAML or TOML front matter into clean HTML using **pulldown-cmark** and **Tera** templates, generates automatic heading anchors, Table of Contents, tag archive pages, **RSS 2.0** feeds, and `sitemap.xml`, and includes an **Axum** live-reload dev server powered by **notify**.

## Why / Benefits

- **Millisecond Builds:** Compiles Markdown, templates, tags, RSS, and sitemap in a single native Rust binary with zero Node.js/Ruby/Python toolchain bloat.
- **Instant Local Preview:** `mdsite serve` watches `content/`, `templates/`, `static/`, and `site.toml`, rebuilds on save, and pushes a WebSocket reload event to connected browsers automatically.
- **Works Out of the Box, Customizable When Needed:** Ships with clean built-in responsive templates (`base.html`, `index.html`, `post.html`, `tag.html`) that you can selectively override in `templates/`.
- **SEO & Syndication Built In:** Generates valid `rss.xml` and `sitemap.xml` on every build.

## Use Cases

- **Developer blogs & engineering portfolios:** Write posts in Markdown, preview live, and deploy `public/` to GitHub Pages, Cloudflare Pages, or Netlify.
- **Product documentation & changelogs:** Automatic heading anchors, Table of Contents, and reading-time estimates for technical docs.
- **Lightweight marketing or project sites:** Fast static HTML with zero client-side JavaScript overhead in production builds.

## Who It's For

- Developers and technical writers who prefer Markdown + Git workflows over heavy CMS platforms
- Teams wanting a fast, hackable Rust SSG for documentation or static microsites
- Rust engineers interested in `pulldown-cmark`, `tera`, `notify`, and Axum WebSocket live reload

## Features

- YAML (`---`) and TOML (`+++`) front matter parsing (`title`, `date`, `tags`, `draft`, `summary`, `slug`, `template`)
- GitHub-Flavored Markdown (tables, footnotes, strikethrough, task lists)
- Automatic heading anchor IDs (`<h2 id="...">`), Table of Contents extraction, and reading time estimation
- Tera template engine with built-in defaults and file-based overrides
- Tag archive pages (`/tags/<tag>/`), RSS 2.0 (`/rss.xml`), and XML sitemap (`/sitemap.xml`)
- Static search data (`search-index.json`) in the output directory: a JSON array in post order with `title`, `slug`, `tags`, and `summary` (`null` if omitted). The index follows the same draft setting as the generated pages.
- Draft filtering (`--drafts` or `SSG_INCLUDE_DRAFTS=true`)
- Live-reload dev server (`mdsite serve`) with WebSocket `/__livereload` and `notify` file watcher
- Site scaffolding (`mdsite init`) and post generator (`mdsite new "Post Title"`)

## Architecture

```mermaid
flowchart LR
    Config[site.toml + SSG_* Env] --> Builder[Site Builder]
    MD[content/*.md] --> FM[Front Matter YAML/TOML]
    FM --> CM[pulldown-cmark + TOC + Anchors]
    CM --> Tera[Tera Template Engine]
    Templates[Built-in + templates/*] --> Tera
    Tera --> Out[public/: HTML + Tags + rss.xml + sitemap.xml]
    Static[static/*] --> Out
    Watch[notify Watcher] -->|rebuild| Builder
    Builder -->|reload event| WS[Axum Dev Server + /__livereload WS]
```

## Tech Stack

- **Language:** Rust (Edition 2021)
- **Markdown:** `pulldown-cmark`
- **Templates:** `tera`
- **Front Matter & Config:** `serde_yaml`, `toml`
- **Dev Server & Watcher:** `axum` (`ws`), `tower-http` (`fs`), `notify`, `tokio`
- **CLI & Logging:** `clap`, `thiserror`, `tracing`

## Quick Start

### Local (Cargo)

```bash
git clone https://github.com/getSafiq/rust-markdown-static-site.git
cd rust-markdown-static-site
cargo build --release

# Scaffold a new site, build it, and start the live-reload server
mkdir my-blog && cd my-blog
../target/release/mdsite init
../target/release/mdsite new "Hello from Rust"
../target/release/mdsite build --drafts
../target/release/mdsite serve --port 3000
```

### Docker

```bash
docker build -t rust-markdown-static-site .
docker run --rm -v "$(pwd)/my-blog:/site" -p 3000:3000 rust-markdown-static-site
```

## Configuration

Configure via `site.toml` in the site root or override with environment variables:

| Environment Variable | `site.toml` / CLI | Default | Description |
| --- | --- | --- | --- |
| `SSG_ROOT` | `-r, --root` | `.` | Site root directory |
| `SSG_BASE_URL` | `base_url` | `https://example.com` | Canonical site URL for RSS & sitemap |
| `SSG_OUTPUT_DIR` | `output_dir` | `public` | Generated static output directory |
| `SSG_INCLUDE_DRAFTS` | `include_drafts` / `--drafts` | `false` | Include posts marked `draft: true` |
| `SSG_HOST` | `--host` (`serve`) | `127.0.0.1` | Dev server bind host |
| `SSG_PORT` | `-p, --port` (`serve`) | `3000` | Dev server listening port |
| `RUST_LOG` | *(env only)* | `info` | Tracing log level filter |

## Testing

```bash
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test --all-targets
```

## Project Structure

```text
rust-markdown-static-site/
├── src/
│   ├── builder.rs     # Static site build pipeline & live-reload injection
│   ├── config.rs      # site.toml loader & SSG_* env overrides
│   ├── error.rs       # Typed SiteError definitions
│   ├── frontmatter.rs # YAML & TOML front matter parser + slugify
│   ├── lib.rs         # Public library exports
│   ├── main.rs        # mdsite CLI (init, build, serve, new)
│   ├── markdown.rs    # pulldown-cmark renderer, TOC & reading time
│   ├── rss.rs         # RSS 2.0 and sitemap.xml generators
│   ├── scaffold.rs    # Starter site and new-post scaffolding
│   ├── server.rs      # Axum static server, WebSocket live reload & notify watcher
│   └── template.rs    # Tera loader with built-in default templates
├── tests/
│   └── integration_tests.rs
├── Cargo.toml
├── Dockerfile
└── README.md
```

## Roadmap

- [ ] Paginated index and tag archive pages (`paginate_by`)
- [ ] Build-time syntax highlighting for fenced code blocks (`syntect`)
- [ ] Incremental rebuilds (only re-render modified Markdown files)
- [x] Client-side static search index (`search-index.json`)

## Contributing

Contributions are warmly welcome! Whether you want to add pagination, syntax highlighting, theme presets, or incremental rebuilds, we'd love your help.

- Read our [Contributing Guide](CONTRIBUTING.md) for setup and PR conventions.
- Check out open [`good first issue`](https://github.com/getSafiq/rust-markdown-static-site/labels/good%20first%20issue) tickets to find a great starting point.
- Participation is governed by our [Code of Conduct](CODE_OF_CONDUCT.md).

## License

Licensed under the [MIT License](LICENSE).

## Author

**MD. Safiqul Islam Sumon**
- GitHub: [https://github.com/getSafiq](https://github.com/getSafiq)
- LinkedIn: [https://www.linkedin.com/in/safiqul-islam-sumon/](https://www.linkedin.com/in/safiqul-islam-sumon/)
