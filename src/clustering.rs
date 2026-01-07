use anyhow::Result;
use strsim::jaro_winkler;

use crate::db::{Article, Database};

const SIMILARITY_THRESHOLD: f64 = 0.75;

pub struct Clusterer<'a> {
    db: &'a Database,
}

impl<'a> Clusterer<'a> {
    pub fn new(db: &'a Database) -> Self {
        Clusterer { db }
    }

    pub fn cluster_recent_articles(&self, hours: i64) -> Result<()> {
        let articles = self.db.get_recent_articles(hours)?;
        
        // Get articles that aren't yet clustered
        let unclustered: Vec<_> = articles
            .iter()
            .filter(|a| a.cluster_id.is_none())
            .collect();

        for article in unclustered {
            let article_id = article.id.expect("Article should have ID");
            
            // Try to find existing cluster this article belongs to
            let mut found_cluster = false;
            
            // Get all clusters from last 48 hours
            let potential_clusters = self.db.get_clusters_needing_analysis()?;
            
            for cluster in potential_clusters {
                let cluster_articles = self.db.get_articles_in_cluster(cluster.id)?;
                
                // Check if this article is similar to any article in the cluster
                for cluster_article in &cluster_articles {
                    if self.are_similar(&article.title, &cluster_article.title) {
                        self.db.assign_article_to_cluster(article_id, cluster.id)?;
                        found_cluster = true;
                        break;
                    }
                }
                
                if found_cluster {
                    break;
                }
            }
            
            // If no cluster found, create new one
            if !found_cluster {
                let topic = self.extract_topic(&article.title);
                let cluster_id = self.db.create_cluster(&topic)?;
                self.db.assign_article_to_cluster(article_id, cluster_id)?;
            }
        }

        Ok(())
    }

    fn are_similar(&self, title1: &str, title2: &str) -> bool {
        let t1 = self.normalize_title(title1);
        let t2 = self.normalize_title(title2);
        
        // Use Jaro-Winkler similarity
        let similarity = jaro_winkler(&t1, &t2);
        
        // Also check for common key phrases
        let words1: Vec<&str> = t1.split_whitespace().filter(|w| w.len() > 4).collect();
        let words2: Vec<&str> = t2.split_whitespace().filter(|w| w.len() > 4).collect();
        
        let common_words = words1.iter()
            .filter(|w| words2.contains(w))
            .count();
        
        let min_words = words1.len().min(words2.len());
        let word_overlap = if min_words > 0 {
            common_words as f64 / min_words as f64
        } else {
            0.0
        };
        
        similarity >= SIMILARITY_THRESHOLD || word_overlap >= 0.5
    }

    fn normalize_title(&self, title: &str) -> String {
        title
            .to_lowercase()
            .chars()
            .filter(|c| c.is_alphanumeric() || c.is_whitespace())
            .collect::<String>()
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
    }

    fn extract_topic(&self, title: &str) -> String {
        // Simple topic extraction - take first 50 chars or until punctuation
        let normalized = self.normalize_title(title);
        let words: Vec<&str> = normalized.split_whitespace().collect();
        
        // Take first 5-7 meaningful words
        let topic_words: Vec<&str> = words.iter()
            .filter(|w| w.len() > 3) // Skip short words
            .take(7)
            .copied()
            .collect();
        
        if topic_words.is_empty() {
            title.chars().take(50).collect()
        } else {
            topic_words.join(" ")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_similarity() {
        let clusterer = Clusterer::new(&Database::new(std::path::Path::new(":memory:")).unwrap());
        
        assert!(clusterer.are_similar(
            "Trump announces new tariffs on China",
            "Trump to impose tariffs on Chinese goods"
        ));
        
        assert!(clusterer.are_similar(
            "Biden signs climate bill into law",
            "President Biden signs historic climate legislation"
        ));
        
        assert!(!clusterer.are_similar(
            "Trump announces new tariffs",
            "Biden signs climate bill"
        ));
    }
}
