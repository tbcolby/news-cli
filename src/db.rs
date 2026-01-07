use anyhow::Result;
use chrono::{DateTime, Utc};
use rusqlite::{params, Connection};
use std::path::Path;

pub struct Database {
    conn: Connection,
}

impl Database {
    pub fn new(path: &Path) -> Result<Self> {
        let conn = Connection::open(path)?;
        let db = Database { conn };
        db.init_schema()?;
        Ok(db)
    }

    fn init_schema(&self) -> Result<()> {
        self.conn.execute_batch(
            r#"
            CREATE TABLE IF NOT EXISTS articles (
                id INTEGER PRIMARY KEY,
                title TEXT NOT NULL,
                url TEXT UNIQUE NOT NULL,
                source_name TEXT NOT NULL,
                source_bias TEXT NOT NULL,
                source_type TEXT NOT NULL,
                source_country TEXT NOT NULL,
                published_at TEXT NOT NULL,
                fetched_at TEXT NOT NULL,
                content TEXT,
                cluster_id INTEGER
            );

            CREATE TABLE IF NOT EXISTS clusters (
                id INTEGER PRIMARY KEY,
                topic TEXT NOT NULL,
                created_at TEXT NOT NULL,
                article_count INTEGER DEFAULT 0,
                analysis_status TEXT DEFAULT 'pending',
                analysis_result TEXT
            );

            CREATE TABLE IF NOT EXISTS reading_history (
                id INTEGER PRIMARY KEY,
                cluster_id INTEGER NOT NULL,
                read_at TEXT NOT NULL,
                FOREIGN KEY (cluster_id) REFERENCES clusters(id)
            );

            CREATE INDEX IF NOT EXISTS idx_articles_cluster ON articles(cluster_id);
            CREATE INDEX IF NOT EXISTS idx_articles_published ON articles(published_at);
            CREATE INDEX IF NOT EXISTS idx_clusters_created ON clusters(created_at);
            "#,
        )?;
        Ok(())
    }

    pub fn insert_article(&self, article: &Article) -> Result<i64> {
        self.conn.execute(
            r#"
            INSERT OR IGNORE INTO articles 
            (title, url, source_name, source_bias, source_type, source_country, published_at, fetched_at, content)
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)
            "#,
            params![
                article.title,
                article.url,
                article.source_name,
                article.source_bias,
                article.source_type,
                article.source_country,
                article.published_at.to_rfc3339(),
                article.fetched_at.to_rfc3339(),
                article.content,
            ],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    pub fn create_cluster(&self, topic: &str) -> Result<i64> {
        self.conn.execute(
            "INSERT INTO clusters (topic, created_at) VALUES (?1, ?2)",
            params![topic, Utc::now().to_rfc3339()],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    pub fn assign_article_to_cluster(&self, article_id: i64, cluster_id: i64) -> Result<()> {
        self.conn.execute(
            "UPDATE articles SET cluster_id = ?1 WHERE id = ?2",
            params![cluster_id, article_id],
        )?;
        
        // Update cluster article count
        self.conn.execute(
            "UPDATE clusters SET article_count = (SELECT COUNT(*) FROM articles WHERE cluster_id = ?1) WHERE id = ?1",
            params![cluster_id],
        )?;
        Ok(())
    }

    pub fn get_recent_articles(&self, hours: i64) -> Result<Vec<Article>> {
        let cutoff = Utc::now() - chrono::Duration::hours(hours);
        let mut stmt = self.conn.prepare(
            r#"
            SELECT id, title, url, source_name, source_bias, source_type, source_country, 
                   published_at, fetched_at, content, cluster_id
            FROM articles 
            WHERE published_at > ?1
            ORDER BY published_at DESC
            "#,
        )?;

        let articles = stmt
            .query_map(params![cutoff.to_rfc3339()], |row| {
                Ok(Article {
                    id: Some(row.get(0)?),
                    title: row.get(1)?,
                    url: row.get(2)?,
                    source_name: row.get(3)?,
                    source_bias: row.get(4)?,
                    source_type: row.get(5)?,
                    source_country: row.get(6)?,
                    published_at: row.get::<_, String>(7)?.parse().unwrap(),
                    fetched_at: row.get::<_, String>(8)?.parse().unwrap(),
                    content: row.get(9)?,
                    cluster_id: row.get(10)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;

        Ok(articles)
    }

    pub fn get_clusters_needing_analysis(&self) -> Result<Vec<Cluster>> {
        let mut stmt = self.conn.prepare(
            r#"
            SELECT id, topic, created_at, article_count, analysis_status, analysis_result
            FROM clusters 
            WHERE analysis_status = 'pending' AND article_count >= 3
            ORDER BY created_at DESC
            "#,
        )?;

        let clusters = stmt
            .query_map([], |row| {
                Ok(Cluster {
                    id: row.get(0)?,
                    topic: row.get(1)?,
                    created_at: row.get::<_, String>(2)?.parse().unwrap(),
                    article_count: row.get(3)?,
                    analysis_status: row.get(4)?,
                    analysis_result: row.get(5)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;

        Ok(clusters)
    }

    pub fn update_cluster_analysis(&self, cluster_id: i64, analysis: &str) -> Result<()> {
        self.conn.execute(
            "UPDATE clusters SET analysis_status = 'complete', analysis_result = ?1 WHERE id = ?2",
            params![analysis, cluster_id],
        )?;
        Ok(())
    }

    pub fn get_articles_in_cluster(&self, cluster_id: i64) -> Result<Vec<Article>> {
        let mut stmt = self.conn.prepare(
            r#"
            SELECT id, title, url, source_name, source_bias, source_type, source_country,
                   published_at, fetched_at, content, cluster_id
            FROM articles 
            WHERE cluster_id = ?1
            ORDER BY published_at DESC
            "#,
        )?;

        let articles = stmt
            .query_map(params![cluster_id], |row| {
                Ok(Article {
                    id: Some(row.get(0)?),
                    title: row.get(1)?,
                    url: row.get(2)?,
                    source_name: row.get(3)?,
                    source_bias: row.get(4)?,
                    source_type: row.get(5)?,
                    source_country: row.get(6)?,
                    published_at: row.get::<_, String>(7)?.parse().unwrap(),
                    fetched_at: row.get::<_, String>(8)?.parse().unwrap(),
                    content: row.get(9)?,
                    cluster_id: row.get(10)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;

        Ok(articles)
    }
    
    pub fn cleanup_old_articles(&self, keep_days: i64) -> Result<usize> {
        let cutoff = Utc::now() - chrono::Duration::days(keep_days);
        
        // Delete old clusters first (cascades won't work with our schema)
        let deleted_clusters = self.conn.execute(
            "DELETE FROM clusters WHERE created_at < ?1",
            params![cutoff.to_rfc3339()],
        )?;
        
        // Delete old articles
        let deleted_articles = self.conn.execute(
            "DELETE FROM articles WHERE published_at < ?1",
            params![cutoff.to_rfc3339()],
        )?;
        
        // Vacuum to reclaim space
        self.conn.execute_batch("VACUUM")?;
        
        Ok(deleted_articles)
    }
    
    pub fn get_db_stats(&self) -> Result<(usize, usize, i64)> {
        let article_count: usize = self.conn.query_row(
            "SELECT COUNT(*) FROM articles",
            [],
            |row| row.get(0),
        )?;
        
        let cluster_count: usize = self.conn.query_row(
            "SELECT COUNT(*) FROM clusters",
            [],
            |row| row.get(0),
        )?;
        
        let db_size: i64 = self.conn.query_row(
            "SELECT page_count * page_size FROM pragma_page_count(), pragma_page_size()",
            [],
            |row| row.get(0),
        )?;
        
        Ok((article_count, cluster_count, db_size))
    }
}

#[derive(Debug, Clone)]
pub struct Article {
    pub id: Option<i64>,
    pub title: String,
    pub url: String,
    pub source_name: String,
    pub source_bias: String,
    pub source_type: String,
    pub source_country: String,
    pub published_at: DateTime<Utc>,
    pub fetched_at: DateTime<Utc>,
    pub content: Option<String>,
    pub cluster_id: Option<i64>,
}

#[derive(Debug, Clone)]
pub struct Cluster {
    pub id: i64,
    pub topic: String,
    pub created_at: DateTime<Utc>,
    pub article_count: i64,
    pub analysis_status: String,
    pub analysis_result: Option<String>,
}
