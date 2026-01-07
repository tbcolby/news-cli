use anyhow::Result;
use std::collections::HashMap;
use std::process::Command;

use crate::db::{Article, Cluster, Database};

pub struct Analyzer<'a> {
    db: &'a Database,
}

impl<'a> Analyzer<'a> {
    pub fn new(db: &'a Database) -> Self {
        Analyzer { db }
    }

    pub fn analyze_cluster(&self, cluster: &Cluster) -> Result<String> {
        let articles = self.db.get_articles_in_cluster(cluster.id)?;
        
        if articles.len() < 3 {
            return Ok("Insufficient coverage for analysis".to_string());
        }

        // Group articles by bias
        let mut by_bias: HashMap<String, Vec<&Article>> = HashMap::new();
        for article in &articles {
            by_bias.entry(article.source_bias.clone())
                .or_insert_with(Vec::new)
                .push(article);
        }

        // Build analysis prompt
        let prompt = self.build_analysis_prompt(&cluster.topic, &articles, &by_bias);
        
        // Call Warp AI
        let analysis = self.call_warp_ai(&prompt)?;
        
        Ok(analysis)
    }

    fn build_analysis_prompt(&self, topic: &str, articles: &[Article], by_bias: &HashMap<String, Vec<&Article>>) -> String {
        let mut prompt = format!(
            "Analyze news coverage of: {}\n\n\
            You are analyzing {} articles from sources across the political spectrum. \
            Your goal is to identify propaganda, bias, and manipulation while extracting agreed-upon facts.\n\n",
            topic, articles.len()
        );

        prompt.push_str("COVERAGE BREAKDOWN:\n");
        for (bias, arts) in by_bias {
            prompt.push_str(&format!("- {} sources: {} articles\n", bias, arts.len()));
        }
        prompt.push_str("\n");

        // Add article summaries grouped by bias
        prompt.push_str("ARTICLES BY BIAS:\n\n");
        for (bias, arts) in by_bias {
            prompt.push_str(&format!("=== {} SOURCES ===\n", bias.to_uppercase()));
            for article in arts {
                prompt.push_str(&format!(
                    "[{}] {}\nURL: {}\n\n",
                    article.source_name, article.title, article.url
                ));
            }
            prompt.push_str("\n");
        }

        prompt.push_str(r#"
ANALYSIS REQUIREMENTS:

1. AGREED FACTS (consensus across >70% of sources regardless of bias):
   - What basic facts do most sources agree on?
   - List ONLY verifiable claims with broad agreement

2. DIVERGENCE ANALYSIS:
   - What do left-leaning sources emphasize that right-leaning sources downplay/omit?
   - What do right-leaning sources emphasize that left-leaning sources downplay/omit?
   - What do international sources cover that US sources ignore?

3. PROPAGANDA MARKERS (flag these explicitly):
   - Emotional manipulation language (fear, anger, us-vs-them framing)
   - Loaded terms and euphemisms (Orwellian redefinition)
   - Passive voice hiding agency ("mistakes were made")
   - Assertions without evidence or anonymous sourcing
   - Identical phrasing across multiple outlets (coordinated messaging)
   - Ad hominem attacks vs. substantive critique
   - Omission of key context or counter-evidence

4. STATE MEDIA PERSPECTIVE (if applicable):
   - Are any state-funded sources present?
   - What angle do they take vs. independent sources?

5. RELIABILITY ASSESSMENT:
   - Which specific sources provide the most factual, least manipulative coverage?
   - Which sources show the most propaganda markers?

FORMAT YOUR RESPONSE AS:

=== AGREED FACTS ===
[bullet points]

=== BIAS DIVERGENCE ===
Left emphasis: [point]
Right emphasis: [point]
Omitted by US media: [point]

=== PROPAGANDA FLAGS ===
⚠️  [specific warning with source]
⚠️  [specific warning with source]

=== MOST RELIABLE SOURCES FOR THIS STORY ===
[sources that showed least manipulation]

=== SOURCES TO BE SKEPTICAL OF ===
[sources that showed propaganda markers]
"#);

        prompt
    }

    fn call_warp_ai(&self, prompt: &str) -> Result<String> {
        let output = Command::new("warp")
            .args(&[
                "agent",
                "run",
                "--prompt",
                prompt,
                "--output-format",
                "text"
            ])
            .output()?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            anyhow::bail!("Warp AI failed: {}", stderr);
        }

        let result = String::from_utf8(output.stdout)?;
        Ok(result.trim().to_string())
    }

    pub fn analyze_pending_clusters(&self) -> Result<usize> {
        let clusters = self.db.get_clusters_needing_analysis()?;
        let mut analyzed = 0;

        for cluster in clusters {
            println!("Analyzing: {} ({} articles)...", cluster.topic, cluster.article_count);
            
            match self.analyze_cluster(&cluster) {
                Ok(analysis) => {
                    self.db.update_cluster_analysis(cluster.id, &analysis)?;
                    analyzed += 1;
                    println!("✓ Analysis complete\n");
                }
                Err(e) => {
                    eprintln!("✗ Analysis failed: {}\n", e);
                }
            }
        }

        Ok(analyzed)
    }
}
