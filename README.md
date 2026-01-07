# news-cli

Command-line news aggregator with bias detection and propaganda flagging, powered by Warp AI.

## Problem Statement

In an era of authoritarianism, propaganda, and Orwellian manipulation, staying informed requires:
- **Source diversity** across political spectrum and geography
- **Bias detection** to identify left/right framing differences
- **Propaganda flagging** to catch emotional manipulation, loaded language, and coordinated messaging
- **Zero cost** - no subscriptions

## Features

### Multi-Category, Multi-Source Aggregation
- **50+ sources** across 11 categories
- **Categories**: news, politics, tech, science, business, finance, security, privacy, climate, health, culture
- Covers full political spectrum (far-left to far-right)
- International and independent sources
- State-funded media explicitly flagged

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

### 0. List Categories
```bash
news categories
```
Shows all 11 categories and source counts.

### 1. Fetch News
```bash
news fetch                            # Fetch from all 50+ sources
news fetch --categories tech,science  # Fetch only tech/science (faster)
news fetch --categories politics      # Politics only
```
Fetches latest articles from sources, stores in SQLite, and auto-clusters similar stories.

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
news search "quantum" --categories science
news search "AI" --categories tech,business
news search "greenland" --hours 24
```
Quickly find articles by keyword. Filter by category for focused results.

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

## Source Categories (50+ sources)

### News & Politics (23 sources)
AP, Reuters, BBC, NPR, Guardian, WSJ, The Hill, Axios, Al Jazeera, DW, France24, ProPublica, Intercept, Democracy Now, Common Dreams, Breitbart, Gateway Pundit, Daily Wire, OANN, Jacobin, CounterPunch, RT

### Technology (12 sources)
Ars Technica, The Verge, TechCrunch, Hacker News, MIT Tech Review, Wired, Axios, EFF, Krebs, Schneier, The Record, Intercept

### Science (13 sources)
Quanta, Science Daily, Phys.org, Nature, Scientific American, MIT Tech Review, Ars Technica, Wired, Hacker News, Inside Climate News, Climate Central, Grist, STAT

### Business & Finance (11 sources)
Reuters, WSJ, Bloomberg, FT, MarketWatch, Zero Hedge, Axios, TechCrunch

### Security & Privacy (6 sources)
Krebs, Schneier, EFF, The Record, Ars Technica, Intercept

### Climate & Health (11 sources)
Guardian, Common Dreams, Inside Climate News, Climate Central, Grist, STAT, MedPage, Nature, Scientific American, Science Daily

### Culture (6 sources)
NPR, Daily Wire, The Verge, Wired, Pitchfork, The Quietus

**Bias Distribution:**
- **Far-Left**: Jacobin, CounterPunch, Truthout
- **Left**: Guardian, Democracy Now, Intercept, Common Dreams, Grist
- **Center-Left**: NPR, ProPublica, DW, Verge, Wired, EFF, Scientific American, Inside Climate
- **Center**: AP, Reuters, BBC, The Hill, Axios, Al Jazeera, France24, Ars Technica, TechCrunch, Hacker News, MIT Tech, Quanta, Science Daily, Phys, Nature, Bloomberg, MarketWatch, Krebs, Schneier, Record, STAT, MedPage, Climate Central, Pitchfork, Quietus
- **Center-Right**: WSJ, FT
- **Right**: Daily Wire, Zero Hedge
- **Far-Right**: Breitbart, Gateway Pundit, OANN
- **State Propaganda**: RT (Russia), Al Jazeera (Qatar), DW/France24 (public broadcasters)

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
