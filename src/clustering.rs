use anyhow::Result;
use strsim::jaro_winkler;
use std::collections::HashSet;

use crate::db::Database;

// Balanced thresholds for clustering
const JARO_THRESHOLD: f64 = 0.72;
const WORD_OVERLAP_THRESHOLD: f64 = 0.40;
const KEY_ENTITY_MATCH_THRESHOLD: usize = 2; // Require at least 2 matching entities
const MIN_CLUSTER_SIMILARITY: f64 = 0.5; // Minimum score to join a cluster

pub struct Clusterer<'a> {
    db: &'a Database,
}

impl<'a> Clusterer<'a> {
    pub fn new(db: &'a Database) -> Self {
        Clusterer { db }
    }

    pub fn cluster_recent_articles(&self, hours: i64) -> Result<()> {
        let all_articles = self.db.get_recent_articles(hours)?;
        
        // Reset all cluster assignments for re-clustering
        // (This is a simple approach; for production you'd want incremental clustering)
        
        let mut clusters: Vec<Vec<usize>> = Vec::new();
        
        // Cluster articles using single-linkage clustering
        for (i, article) in all_articles.iter().enumerate() {
            let mut best_cluster: Option<usize> = None;
            let mut best_similarity = 0.0;
            
            // Find best matching cluster
            for (cluster_idx, cluster) in clusters.iter().enumerate() {
                for &article_idx in cluster {
                    let similarity = self.similarity_score(
                        &article.title,
                        &all_articles[article_idx].title
                    );
                    
                    if similarity > best_similarity {
                        best_similarity = similarity;
                        best_cluster = Some(cluster_idx);
                    }
                }
            }
            
            // Add to best cluster or create new one
            // Only join cluster if similarity is above threshold
            if best_cluster.is_some() && best_similarity >= MIN_CLUSTER_SIMILARITY {
                clusters[best_cluster.unwrap()].push(i);
            } else {
                clusters.push(vec![i]);
            }
        }
        
        // Persist clusters to database
        for cluster_articles in clusters {
            if cluster_articles.is_empty() {
                continue;
            }
            
            // Use the most representative title for topic
            let representative = &all_articles[cluster_articles[0]];
            let topic = self.extract_topic(&representative.title);
            let cluster_id = self.db.create_cluster(&topic)?;
            
            for &idx in &cluster_articles {
                if let Some(article_id) = all_articles[idx].id {
                    self.db.assign_article_to_cluster(article_id, cluster_id)?;
                }
            }
        }

        Ok(())
    }

    fn similarity_score(&self, title1: &str, title2: &str) -> f64 {
        let t1 = self.normalize_title(title1);
        let t2 = self.normalize_title(title2);
        
        // Extract key entities (capitalized words, likely proper nouns)
        let entities1 = self.extract_key_entities(title1);
        let entities2 = self.extract_key_entities(title2);
        
        // Check for key entity overlap (strong signal)
        let entity_overlap = entities1.intersection(&entities2).count();
        if entity_overlap >= KEY_ENTITY_MATCH_THRESHOLD {
            return 1.0; // Strong match
        }
        
        // Use Jaro-Winkler similarity
        let jaro_sim = jaro_winkler(&t1, &t2);
        
        // Check for significant word overlap
        let words1: HashSet<&str> = t1.split_whitespace().filter(|w| w.len() > 4).collect();
        let words2: HashSet<&str> = t2.split_whitespace().filter(|w| w.len() > 4).collect();
        
        let common_words = words1.intersection(&words2).count();
        let min_words = words1.len().min(words2.len());
        let word_overlap = if min_words > 0 {
            common_words as f64 / min_words as f64
        } else {
            0.0
        };
        
        // Combined score: max of different similarity measures
        let mut score: f64 = 0.0;
        if jaro_sim >= JARO_THRESHOLD {
            score = score.max(jaro_sim);
        }
        if word_overlap >= WORD_OVERLAP_THRESHOLD {
            score = score.max(word_overlap);
        }
        
        score
    }
    
    fn extract_key_entities(&self, title: &str) -> HashSet<String> {
        let mut entities = HashSet::new();
        
        // Common words to skip (not entities)
        let skip_words: HashSet<&str> = [
            "the", "and", "with", "says", "after", "from", "over", "white", "house", 
            "news", "president", "washington", "new", "york", "times", "live", "updates"
        ].iter().copied().collect();
        
        // Extract capitalized words (likely proper nouns/entities)
        for word in title.split_whitespace() {
            let clean = word.trim_matches(|c: char| !c.is_alphanumeric());
            let lower = clean.to_lowercase();
            
            if clean.len() > 3 
               && clean.chars().next().unwrap().is_uppercase() 
               && !skip_words.contains(lower.as_str()) {
                entities.insert(lower);
            }
        }
        
        entities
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
        // Extract key entities first for better topic
        let entities = self.extract_key_entities(title);
        
        if !entities.is_empty() {
            // Use entities as topic
            let mut entity_vec: Vec<String> = entities.into_iter().collect();
            entity_vec.sort();
            return entity_vec.join(" ");
        }
        
        // Fallback to first meaningful words
        let normalized = self.normalize_title(title);
        let words: Vec<&str> = normalized.split_whitespace().collect();
        
        let topic_words: Vec<&str> = words.iter()
            .filter(|w| w.len() > 3)
            .take(5)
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
