# sciforatlas — Refactoring, Optimization and Local Literature Analysis

## 1. Project location

```text
\\wsl$\Ubuntu-24.04\home\ali\projects\sciforatlas
```

Existing stack: Rust, Tauri, React, TypeScript and SQLite.

First, inspect the entire repository, architecture, dependencies, frontend, backend, database, documentation and existing functionality. Understand the current implementation before making changes.

## 2. Remove unnecessary functionality

Completely remove the following standalone features:

- Dataset discovery and search
- Evidence search
- Monitoring and alerts

Remove their associated:

- UI components and navigation entries
- Backend commands and services
- API integrations
- Unused database structures
- Dependencies
- Configuration entries
- Tests and documentation specific to removed features

Preserve dataset links extracted from scientific articles. Dataset discovery as a separate service is no longer needed.

Review the remaining software critically. Identify redundant components, unnecessary abstractions, duplicated logic, unused dependencies and unfinished functionality.

Remove unnecessary complexity without breaking useful existing features or deleting saved user data.

## 3. Performance optimization

Prioritize speed, low memory consumption and maintainability.

- Keep computational operations in Rust.
- Avoid unnecessary frontend processing.
- Reduce redundant API requests and database queries.
- Optimize SQLite queries and indexes.
- Use bounded parallel processing where beneficial.
- Avoid unnecessary data copying, serialization and cloning.
- Use incremental processing and caching.
- Reduce frontend re-rendering.
- Remove unused dependencies.
- Keep the application responsive during expensive operations.
- Evaluate startup time, binary size and memory consumption.

Do not introduce additional frameworks or dependencies unless justified.

Measure performance before and after optimization. Do not make unsupported performance claims.

## 4. New module: Literature Analysis

Introduce a new main section called **Literature Analysis**, containing three subsections:

- Documents
- Article Analysis
- Collection Analysis

All processing should work locally and offline.

### 4.1 Documents — PDF to Markdown

Allow the user to select a local folder containing scientific PDF files, Markdown files or both.

Use pdf-inspector as the primary PDF parsing library.

Repository:
https://github.com/firecrawl/pdf-inspector

Rust API:
https://github.com/firecrawl/pdf-inspector/blob/main/docs/rust-api.md

Integrate it directly into the Rust backend using its documented library API.

Requirements:

- Select a folder through the native file dialog.
- Detect PDF and Markdown files.
- Support optional recursive folder scanning.
- Convert PDFs into Markdown.
- Preserve headings, paragraphs, captions and tables where possible.
- Preserve original PDF files.
- Allow selection of an output folder.
- Skip previously converted, unchanged PDFs.
- Detect scanned or unreadable PDFs.
- Display processing progress and individual errors.
- Support cancellation and bounded parallel processing.

Do not add Python, OCR, LLMs, cloud services or GPU requirements at this stage.

### 4.2 Article Analysis

Analyze each Markdown article individually and extract structured information:

- Title
- DOI
- Authors
- Publication year
- Keywords
- Methods
- Materials
- Figure captions
- Table captions
- Equations
- Key findings
- Dataset links
- Source code links
- Supplementary materials
- References

Additionally, calculate:

- Total word count
- Unique word count
- Word frequency
- Frequent two-word phrases
- Frequent three-word phrases
- Section-level word frequencies

Use lightweight, deterministic text-processing methods:

- Section and heading detection
- Regular expressions
- Tokenization
- Stopword filtering
- Phrase frequency analysis
- URL and DOI extraction
- TF-IDF for candidate keyword identification

Distinguish author-provided keywords from automatically extracted keywords.

Distinguish the article's own DOI from cited DOIs.

Exclude bibliography content from general word-frequency calculations by default.

Do not generate unsupported scientific interpretations. Methods, materials and findings should be extracted from identifiable sections or passages. If information cannot be reliably identified, mark it as unavailable.

Retain original source passages and locations where available.

Store structured results in SQLite and support JSON and CSV export.

### 4.3 Collection Analysis

Analyze all Markdown articles within a selected folder as a single scientific literature collection.

Calculate:

- Number of articles
- Publication year distribution
- Most frequent scientific terms
- Most frequent scientific phrases
- Keyword document frequency
- TF-IDF keyword importance
- Keyword co-occurrence
- Frequently reported methods and materials
- Author frequency
- Cited DOI frequency
- Article similarity
- Vocabulary overlap

Distinguish between:

- Term frequency: how often a term appears.
- Document frequency: how many articles contain a term.
- Normalized frequency: occurrences per 1,000 words.

Avoid allowing longer articles to dominate collection statistics. Identify duplicate articles using DOI and content hashes.

### 4.4 Statistical visualizations

Provide clean, interactive, publication-oriented figures:

| Visualization        | Purpose                            |
| -------------------- | ---------------------------------- |
| Horizontal bar chart | Most frequent terms and phrases    |
| Line or bar chart    | Publications over time             |
| Heatmap              | Keyword co-occurrence              |
| Heatmap              | Article similarity                 |
| Stacked bar chart    | Methods and materials distribution |
| Box plot             | Article word-count distribution    |

Use existing frontend visualization dependencies where possible. Otherwise, evaluate a single lightweight charting library.

Include:

- Configurable top-N results
- Search and filtering
- Raw and normalized frequencies
- Custom stopwords
- Section selection
- CSV export
- SVG or PNG figure export
- Light and dark mode compatibility

Avoid decorative visualizations that provide little scientific value.

## 5. Architecture

Maintain a clear separation between:

- PDF conversion
- Markdown parsing
- Article information extraction
- Text statistics
- Collection statistics
- Persistence
- Visualization

Use the existing project architecture wherever practical. Do not create unnecessary architectural layers.

Perform computational work in Rust. Use React primarily for interaction and visualization.

Consider the following Rust libraries only where needed:

| Library              | Purpose             |
| -------------------- | ------------------- |
| pdf-inspector        | PDF conversion      |
| walkdir              | Directory traversal |
| rayon                | Parallel processing |
| pulldown-cmark       | Markdown parsing    |
| regex                | Pattern extraction  |
| unicode-segmentation | Tokenization        |
| blake3               | Content hashing     |
| serde                | Serialization       |

Reuse existing dependencies before introducing new ones.

## 6. User experience

Keep the interface simple.

The intended workflow is:

1. Select a local folder.
2. Detect documents.
3. Convert PDFs to Markdown.
4. Analyze individual articles.
5. Generate collection statistics.
6. Explore and export results.

Allow users to analyze existing Markdown files without repeating PDF conversion.

Do not automatically upload documents or communicate with external services.

## 7. Testing and validation

Test against representative scientific articles, including:

- Single-column and double-column publications
- Articles with equations
- Articles with extensive references
- Articles with supplementary material links
- Articles containing tables
- Duplicate articles
- Missing DOI information
- Malformed or incomplete documents
- Scanned PDFs
- Large document collections

Benchmark collections of approximately 10, 100 and 1,000 articles where practical.

Measure:

- PDF conversion time
- Article analysis time
- Collection analysis time
- Peak memory consumption
- Cache effectiveness
- Application responsiveness

Run existing tests, formatting, linting, type checking and build checks.

## 8. Implementation principles

- Simple, readable and maintainable code.
- Natural, concise technical comments.
- No unnecessary AI-generated boilerplate.
- No placeholder functionality.
- No speculative features.
- No unnecessary documentation files.
- No overengineering.
- No fabricated extraction results.
- Preserve Windows and Linux compatibility.

## 9. Execution order

1. Audit the existing repository.
2. Identify unnecessary functionality and dependencies.
3. Remove obsolete features safely.
4. Optimize the existing architecture.
5. Integrate PDF-to-Markdown conversion.
6. Implement individual article analysis.
7. Implement collection analysis.
8. Add statistical visualizations.
9. Test and benchmark.
10. Update the README and relevant documentation.

Implement the changes rather than only producing a development plan.

At completion, provide a concise report containing:

- Removed functionality
- Architectural changes
- New functionality
- Added and removed dependencies
- Performance measurements
- Test results
- Known limitations
- Remaining technical issues

This specification supersedes the previous standalone dataset, evidence-search and monitoring roadmap. Existing discovery, citation mapping and saved-library functionality remain supported.
