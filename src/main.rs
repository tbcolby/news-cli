mod analyzer;
mod clustering;
mod db;
mod fetcher;
mod sources;

use anyhow::Result;
use clap::{Parser, Subcommand};
use std::path::PathBuf;

use analyzer::Analyzer;
use clustering::Clusterer;
use db::Database;
use fetcher::Fetcher;
use sources::SourcesConfig;

#[derive(Parser)]
#[command(name = "news")]
#[command(about = "Command-line news aggregator with bias detection", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Fetch latest news from all sources
    Fetch {
        /// Number of hours to look back (default: 24)
        #[arg(short, long, default_value = "24")]
        hours: i64,
        
        /// Fetch only from specific categories (comma-separated: tech,science)
        #[arg(short, long)]
        categories: Option<String>,
    },
    
    /// Show daily digest with bias analysis
    Digest {
        /// Show stories from last N hours (default: 24)
        #[arg(short, long, default_value = "24")]
        hours: i64,
    },
    
    /// Analyze pending clusters for propaganda/bias
    Analyze,
    
    /// Show detailed view of a story cluster
    Show {
        /// Cluster ID to display
        cluster_id: i64,
    },
    
    /// List all recent clusters
    List {
        /// Number of hours to look back (default: 48)
        #[arg(short, long, default_value = "48")]
        hours: i64,
    },
    
    /// Search articles by keyword
    Search {
        /// Search term
        query: String,
        
        /// Number of hours to search (default: 48)
        #[arg(short, long, default_value = "48")]
        hours: i64,
        
        /// Search only in specific categories (comma-separated)
        #[arg(short, long)]
        categories: Option<String>,
    },
    
    /// Clean up old articles to save space
    Cleanup {
        /// Keep articles from last N days (default: 7)
        #[arg(short, long, default_value = "7")]
        keep_days: i64,
    },
    
    /// Show database statistics
    Stats,
    
    /// List all available categories
    Categories,
}

fn get_db_path() -> PathBuf {
    let mut path = dirs::home_dir().expect("Could not find home directory");
    path.push(".news-cli");
    std::fs::create_dir_all(&path).expect("Could not create .news-cli directory");
    path.push("news.db");
    path
}

fn get_sources_path() -> PathBuf {
    let mut path = std::env::current_exe().expect("Could not get executable path");
    path.pop(); // Remove executable name
    path.pop(); // Go up from debug/release
    path.pop(); // Go up from target
    path.push("sources.toml");
    
    // Fallback: check current directory
    if !path.exists() {
        path = PathBuf::from("sources.toml");
    }
    
    path
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    
    let db_path = get_db_path();
    let db = Database::new(&db_path)?;
    
    let sources_path = get_sources_path();
    let sources_config = SourcesConfig::load(sources_path.to_str().unwrap())?;

    match cli.command {
        Commands::Fetch { hours, categories } => {
            // Filter sources by category if specified
            let sources_to_fetch: Vec<_> = if let Some(cats) = categories {
                let cat_list: Vec<&str> = cats.split(',').map(|s| s.trim()).collect();
                sources_config.sources.iter()
                    .filter(|s| cat_list.iter().any(|cat| s.categories.contains(&cat.to_string())))
                    .cloned()
                    .collect()
            } else {
                sources_config.sources.clone()
            };
            
            println!("Fetching news from {} sources...\n", sources_to_fetch.len());
            
            let fetcher = Fetcher::new();
            let results = fetcher.fetch_all(&sources_to_fetch);
            
            let mut total_articles = 0;
            let mut errors = 0;
            
            for (source_name, result) in results {
                match result {
                    Ok(articles) => {
                        for article in &articles {
                            db.insert_article(article)?;
                        }
                        println!("✓ {}: {} articles", source_name, articles.len());
                        total_articles += articles.len();
                    }
                    Err(e) => {
                        eprintln!("✗ {}: {}", source_name, e);
                        errors += 1;
                    }
                }
            }
            
            println!("\nFetched {} articles from {} sources ({} errors)", 
                     total_articles, sources_config.sources.len() - errors, errors);
            
            // Auto-cluster after fetching
            println!("\nClustering articles...");
            let clusterer = Clusterer::new(&db);
            clusterer.cluster_recent_articles(hours)?;
            println!("✓ Clustering complete");
            
            // Auto-cleanup old articles (keep 7 days)
            println!("\nCleaning up old articles...");
            let deleted = db.cleanup_old_articles(7)?;
            if deleted > 0 {
                println!("✓ Deleted {} old articles", deleted);
            }
        }
        
        Commands::Digest { hours } => {
            let clusters = db.get_clusters_needing_analysis()?;
            
            if clusters.is_empty() {
                println!("No stories found. Run 'news fetch' first.");
                return Ok(());
            }
            
            println!("=== NEWS DIGEST ===\n");
            
            for cluster in &clusters {
                let articles = db.get_articles_in_cluster(cluster.id)?;
                
                // Count by bias
                let mut bias_counts = std::collections::HashMap::new();
                for article in &articles {
                    *bias_counts.entry(&article.source_bias).or_insert(0) += 1;
                }
                
                println!("📰 {} (ID: {})", cluster.topic, cluster.id);
                println!("   Coverage: {} articles", cluster.article_count);
                print!("   Bias: ");
                for (bias, count) in &bias_counts {
                    print!("{}: {} ", bias, count);
                }
                println!();
                
                if let Some(analysis) = &cluster.analysis_result {
                    println!("\n{}\n", analysis);
                } else {
                    println!("   Status: Pending analysis\n");
                }
                
                println!("---\n");
            }
        }
        
        Commands::Analyze => {
            println!("Analyzing pending clusters...\n");
            let analyzer = Analyzer::new(&db);
            let count = analyzer.analyze_pending_clusters()?;
            println!("\nAnalyzed {} clusters", count);
        }
        
        Commands::Show { cluster_id } => {
            let cluster = db.get_clusters_needing_analysis()?
                .into_iter()
                .find(|c| c.id == cluster_id)
                .ok_or_else(|| anyhow::anyhow!("Cluster {} not found", cluster_id))?;
            
            let articles = db.get_articles_in_cluster(cluster_id)?;
            
            println!("=== {} ===\n", cluster.topic);
            println!("Coverage: {} articles\n", articles.len());
            
            if let Some(analysis) = &cluster.analysis_result {
                println!("{}\n", analysis);
            } else {
                println!("No analysis available yet. Run 'news analyze' first.\n");
            }
            
            println!("=== ALL ARTICLES ===\n");
            for article in &articles {
                println!("[{}] ({})", article.source_name, article.source_bias);
                println!("{}", article.title);
                println!("{}\n", article.url);
            }
        }
        
        Commands::List { hours } => {
            let articles = db.get_recent_articles(hours)?;
            
            if articles.is_empty() {
                println!("No articles found in the last {} hours", hours);
                return Ok(());
            }
            
            println!("=== RECENT ARTICLES ({} hours) ===\n", hours);
            
            let mut by_cluster: std::collections::HashMap<Option<i64>, Vec<_>> = std::collections::HashMap::new();
            for article in articles {
                by_cluster.entry(article.cluster_id).or_insert_with(Vec::new).push(article);
            }
            
            for (cluster_id, articles) in by_cluster {
                if let Some(cid) = cluster_id {
                    println!("Cluster {} ({} articles):", cid, articles.len());
                } else {
                    println!("Unclustered ({} articles):", articles.len());
                }
                
                for article in &articles {
                    println!("  [{}] {}", article.source_name, article.title);
                }
                println!();
            }
        }
        
        Commands::Search { query, hours, categories } => {
            let articles = db.get_recent_articles(hours)?;
            let query_lower = query.to_lowercase();
            
            // Filter by categories if specified
            let articles: Vec<_> = if let Some(cats) = categories {
                let cat_list: Vec<&str> = cats.split(',').map(|s| s.trim()).collect();
                // We need to check source categories - filter by source name
                let category_sources: Vec<String> = sources_config.sources.iter()
                    .filter(|s| cat_list.iter().any(|cat| s.categories.contains(&cat.to_string())))
                    .map(|s| s.name.clone())
                    .collect();
                articles.into_iter()
                    .filter(|a| category_sources.contains(&a.source_name))
                    .collect()
            } else {
                articles
            };
            
            let matches: Vec<_> = articles.into_iter()
                .filter(|a| a.title.to_lowercase().contains(&query_lower))
                .collect();
            
            if matches.is_empty() {
                println!("No articles found matching '{}'", query);
                return Ok(());
            }
            
            println!("=== SEARCH RESULTS: '{}' ({} matches) ===\n", query, matches.len());
            
            for article in &matches {
                println!("[{}] ({})", article.source_name, article.source_bias);
                println!("{}", article.title);
                println!("{}", article.url);
                println!("Published: {}\n", article.published_at.format("%Y-%m-%d %H:%M"));
            }
        }
        
        Commands::Cleanup { keep_days } => {
            println!("Cleaning up articles older than {} days...", keep_days);
            let deleted = db.cleanup_old_articles(keep_days)?;
            println!("✓ Deleted {} articles", deleted);
            
            let (articles, clusters, size) = db.get_db_stats()?;
            println!("\nRemaining: {} articles, {} clusters", articles, clusters);
            println!("Database size: {:.2} MB", size as f64 / 1_024_000.0);
        }
        
        Commands::Stats => {
            let (articles, clusters, size) = db.get_db_stats()?;
            println!("=== DATABASE STATS ===\n");
            println!("Articles: {}", articles);
            println!("Clusters: {}", clusters);
            println!("Database size: {:.2} MB", size as f64 / 1_024_000.0);
        }
        
        Commands::Categories => {
            let categories = sources_config.get_categories();
            println!("=== AVAILABLE CATEGORIES ===\n");
            for cat in &categories {
                let sources = sources_config.get_by_category(cat);
                println!("{}: {} sources", cat, sources.len());
            }
            println!("\nTotal categories: {}", categories.len());
            println!("\nUsage:");
            println!("  news fetch --categories tech,science");
            println!("  news search \"quantum\" --categories science");
        }
    }

    Ok(())
}
