# news-cli

Command-line news aggregator with bias detection and propaganda flagging, powered by Warp AI.

## Problem Statement

In an era of authoritarianism, propaganda, and Orwellian manipulation, staying informed requires:
- **Source diversity** across political spectrum and geography
- **Bias detection** to identify left/right framing differences
- **Propaganda flagging** to catch emotional manipulation, loaded language, and coordinated messaging
- **Zero cost** - no subscriptions

## Features

### Multi-Source Aggregation
- Fetches from 15+ sources: AP, Reuters, BBC, NPR, The Guardian, WSJ, Al Jazeera, DW, France24, ProPublica, The Intercept, and more
- Covers left, center, and right perspectives
- Includes international and independent sources
- Flags state-funded media explicitly

### Story Clustering
- Groups similar stories across sources to identify major events
- Shows coverage patterns (what's covered by which bias groups)
- Reveals omissions (what left/right/international sources ignore)

### Warp AI Analysis
- Extracts agreed-upon facts vs. spin
- Detects propaganda markers:
  - Emotional manipulation language
  - Loaded terms and Orwellian redefinition
  - Passive voice hiding agency
  - Coordinated messaging (identical phrasing)
  - Anonymous sourcing without evidence
  - Ad hominem vs substantive critique
- Identifies most/least reliable sources per story

## Installation

```bash
cd ~/news-cli
cargo build --release
cargo install --path .
```

Make sure `sources.toml` is in the project directory.

## Usage

### 1. Fetch News
```bash
news fetch
```
Fetches latest articles from all sources, stores in SQLite, and auto-clusters similar stories.

### 2. View Digest
```bash
news digest
```
Shows major stories with coverage breakdown by bias (left/center/right).

### 3. Analyze for Propaganda/Bias
```bash
news analyze
```
Uses Warp AI to analyze each clustered story for:
- Agreed facts
- Bias divergence
- Propaganda markers
- Source reliability assessment

### 4. View Detailed Story
```bash
news show <cluster_id>
```
Shows full analysis + all source articles for a specific story.

### 5. List Recent Articles
```bash
news list --hours 48
```
Lists all articles from last N hours, grouped by cluster.

### 6. Search for Specific Topics
```bash
news search "epstein"
news search "greenland" --hours 24
news search "maduro"
```
Quickly find articles by keyword. Case-insensitive search across titles.

### 7. Database Management
```bash
news stats                    # Show database size and article count
news cleanup --keep-days 3    # Delete articles older than 3 days
```
Automatic cleanup runs after every `fetch` (keeps 7 days by default).

## Typical Workflow

```bash
# Morning routine
news fetch          # Get latest news (1-2 min)
news analyze        # Run AI analysis (2-5 min depending on story count)
news digest         # Read the digest

# Deep dive on specific story
news show 42        # View all angles + propaganda analysis

# Track specific topics
news search "epstein"     # Find all Epstein coverage
news search "venezuela"   # Track Venezuela situation
```

## How It Works

1. **Fetch**: RSS feeds → Parse → Store in SQLite with source metadata (bias, type, country)
2. **Cluster**: Title similarity (Jaro-Winkler + word overlap) groups related stories
3. **Analyze**: Warp AI processes each cluster:
   - Groups articles by bias
   - Identifies consensus facts
   - Flags divergence and propaganda
   - Assesses source reliability
4. **Display**: Shows analysis with clear warnings for manipulation

## Data Storage

- Database: `~/.news-cli/news.db`
- Articles, clusters, and analyses are cached locally
- No external service dependencies (except Warp AI for analysis)

## Source Bias Classifications

Based on media bias research:
- **Left**: The Guardian, Democracy Now, The Intercept, Common Dreams
- **Center-Left**: NPR, ProPublica, Deutsche Welle
- **Center**: AP, Reuters, BBC, The Hill, Axios, France24, Al Jazeera
- **Center-Right**: Wall Street Journal
- **Wire Services**: AP, Reuters (factual baseline)

State-funded sources (Al Jazeera, DW, France24) are flagged to provide awareness of potential government influence.

## Why This Approach Works

1. **Triangulation**: When 10+ sources cover same event, comparing their framing reveals bias
2. **Omission Detection**: What sources *don't* cover is often more revealing than what they do
3. **International Perspective**: Non-US sources provide outside view of US-centric framing
4. **AI Pattern Recognition**: Warp AI identifies manipulation patterns humans might miss
5. **Local Control**: All data cached locally, no algorithmic filtering by platforms

## Future Enhancements

- [ ] Sentiment analysis across sources
- [ ] Historical tracking of source reliability
- [ ] Export analysis as markdown/PDF
- [ ] Integration with TCC for project context
- [ ] Webhook notifications for major stories
- [ ] RSS output for filtered/analyzed news

## License

Built for personal use. Free to modify and extend.

---

**Co-Authored-By: Warp <agent@warp.dev>**
