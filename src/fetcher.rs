use anyhow::Result;
use chrono::Utc;
use feed_rs::parser;
use reqwest::blocking::Client;

use crate::db::Article;
use crate::sources::Source;

pub struct Fetcher {
    client: Client,
}

impl Fetcher {
    pub fn new() -> Self {
        let client = Client::builder()
            .user_agent("news-cli/0.1.0")
            .timeout(std::time::Duration::from_secs(30))
            .build()
            .expect("Failed to create HTTP client");
        
        Fetcher { client }
    }

    pub fn fetch_source(&self, source: &Source) -> Result<Vec<Article>> {
        let response = self.client.get(&source.url).send()?;
        let body = response.text()?;
        let feed = parser::parse(body.as_bytes())?;

        let mut articles = Vec::new();
        let now = Utc::now();

        for entry in feed.entries {
            let title = entry.title
                .map(|t| t.content)
                .unwrap_or_else(|| "Untitled".to_string());

            let url = entry.links
                .first()
                .map(|link| link.href.clone())
                .unwrap_or_default();

            if url.is_empty() {
                continue; // Skip entries without URLs
            }

            let published_at = entry.published
                .or(entry.updated)
                .unwrap_or(now);

            let content = entry.summary
                .map(|s| s.content)
                .or_else(|| entry.content.and_then(|c| c.body));

            let article = Article {
                id: None,
                title,
                url,
                source_name: source.name.clone(),
                source_bias: source.bias.clone(),
                source_type: source.source_type.clone(),
                source_country: source.country.clone(),
                published_at,
                fetched_at: now,
                content,
                cluster_id: None,
            };

            articles.push(article);
        }

        Ok(articles)
    }

    pub fn fetch_all(&self, sources: &[Source]) -> Vec<(String, Result<Vec<Article>>)> {
        sources
            .iter()
            .map(|source| {
                let result = self.fetch_source(source);
                (source.name.clone(), result)
            })
            .collect()
    }
}
