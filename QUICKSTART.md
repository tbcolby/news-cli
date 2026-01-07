# news-cli Quick Reference

## Installation
```bash
cd ~/news-cli
./install.sh
```

## Daily Usage

### Get News
```bash
news fetch              # Fetch from all 15 sources
```

### Read Digest
```bash
news digest             # View today's major stories
news digest --hours 48  # Last 48 hours
```

### Search Topics
```bash
news search "epstein"
news search "greenland"
news search "trump" --hours 24
news search "maduro"
```

### Analyze Bias/Propaganda
```bash
news analyze            # Run Warp AI analysis on all clusters
```

### View Specific Story
```bash
news show 5             # Show cluster #5 with all sources
```

### List Everything
```bash
news list               # See all recent articles by cluster
```

### Manage Database
```bash
news stats              # Check database size
news cleanup            # Delete old articles (keeps 7 days)
```

## Quick Examples

### Morning Routine
```bash
news fetch && news digest
```

### Track Breaking Story
```bash
news search "venezuela"
```

### Deep Dive
```bash
news search "greenland"  # Find the story
news show 7              # View cluster #7 with analysis
```

## What Gets Flagged

### Propaganda Markers
- ⚠️ Emotional manipulation (fear, anger, us-vs-them)
- ⚠️ Loaded terms & Orwellian redefinition
- ⚠️ Passive voice hiding agency
- ⚠️ Coordinated messaging (identical phrasing)
- ⚠️ Anonymous sourcing without evidence
- ⚠️ Ad hominem vs substantive critique

### Bias Detection
- **Left emphasis** vs **Right emphasis**
- **Omitted by US media** (international perspective)
- **State media angles** (Al Jazeera, DW, France24)
- **Source reliability** per story

## Data Location
- Database: `~/.news-cli/news.db`
- Sources: `~/news-cli/sources.toml`

## Source Bias
- **Left**: Guardian, Democracy Now, Intercept, Common Dreams
- **Center-Left**: NPR, ProPublica, DW
- **Center**: AP, Reuters, BBC, Hill, Axios, France24, Al Jazeera
- **Center-Right**: WSJ

State-funded sources flagged: Al Jazeera (Qatar), DW (Germany), France24 (France)

---

**Pro tip**: Use `news search` to quickly check if any sources are covering a topic you heard about.
