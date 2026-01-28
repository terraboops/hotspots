# Attention Sink Test Harness - Implementation Plan

A Rust CLI tool for generating test suites to evaluate LLM attention patterns, positional retrieval accuracy, and reasoning over long contexts.

## Research Foundation

Based on methodologies from:
- **StreamingLLM**: Attention sinks at initial tokens
- **Lost in the Middle (Liu et al.)**: U-shaped retrieval accuracy
- **BABILong**: Multi-hop reasoning with distributed facts (up to 10M tokens)
- **NeedleBench**: Single/multi-needle retrieval and reasoning tasks
- **L-Eval**: Multi-domain evaluation (academic, legal, code, financial)
- **LooGLE**: Long dependency tasks (timeline, computation, multi-info retrieval)

---

## Core Features

### 1. Text Type Generation (Haystack Content)

| Type | Description | Use Case |
|------|-------------|----------|
| **Narrative** | Fiction, essays, stories (PG19-style) | Baseline attention testing |
| **Technical** | Papers, documentation, manuals | Domain-specific retrieval |
| **Code** | Python, JS, Rust, Go, etc. | Code comprehension vs prose |
| **Structured** | JSON, XML, tables, config files | Format-aware attention |

Each type tests whether attention patterns differ across content domains.

### 2. Needle Complexity Levels

| Level | Pattern | Example | Source |
|-------|---------|---------|--------|
| **Simple** | Single fact lookup | "The password is X" | Needle-in-Haystack |
| **Multi-hop** | Fact chaining (A→B→C) | "John has the ball. John gave it to Mary. Where is the ball?" | BABILong |
| **Temporal** | Order-dependent facts | Reconstruct event timeline | LooGLE |
| **Computation** | Numeric reasoning | Count, sum, compare values | LooGLE |

### 3. Position Testing Strategies

```
Position Presets:
├── standard:      [0%, 25%, 50%, 75%, 100%]
├── dense:         [0%, 10%, 20%, ..., 100%]  (11 points)
├── edge_focused:  [0%, 5%, 10%, 20%, 80%, 90%, 95%, 100%]  (U-shape test)
├── middle_focused: [25%, 40%, 45%, 50%, 55%, 60%, 75%]
└── logarithmic:   More samples near edges (attention sink test)
```

### 4. Test Types (from research)

1. **Position Sweep (S-RT)**: Single needle at varying depths
2. **Multi-Needle Retrieval (M-RT)**: Multiple facts distributed throughout
3. **Multi-Needle Reasoning (M-RS)**: Chain facts for inference
4. **Context Scaling**: Fixed position, varying context lengths
5. **Matrix**: Full position × context length grid
6. **Ancestral Trace (ATC)**: All content is relevant (no padding)

---

## Project Structure

```
attention-sink-harness/
├── Cargo.toml
├── corpus/                      # Built-in sample corpora
│   ├── narrative/
│   │   └── pg19_samples.txt     # Public domain fiction
│   ├── technical/
│   │   └── documentation.txt
│   ├── code/
│   │   ├── python_samples.py
│   │   ├── rust_samples.rs
│   │   └── javascript_samples.js
│   └── structured/
│       ├── sample.json
│       └── sample.xml
├── templates/                   # Needle templates
│   ├── simple.toml
│   ├── multi_hop.toml
│   └── temporal.toml
├── src/
│   ├── main.rs
│   ├── lib.rs
│   ├── cli/
│   │   ├── mod.rs
│   │   ├── args.rs              # clap derive structs
│   │   └── commands.rs
│   ├── config/
│   │   ├── mod.rs
│   │   └── schema.rs            # Config validation
│   ├── haystack/
│   │   ├── mod.rs
│   │   ├── narrative.rs         # Lipsum + PG19 style
│   │   ├── technical.rs         # Technical prose generation
│   │   ├── code.rs              # Code snippet generation
│   │   ├── structured.rs        # JSON/XML generation
│   │   └── corpus.rs            # Load from files
│   ├── needle/
│   │   ├── mod.rs
│   │   ├── simple.rs            # Single fact needles
│   │   ├── multi_hop.rs         # Reasoning chains
│   │   ├── temporal.rs          # Timeline facts
│   │   └── value_gen.rs         # UUID, alphanumeric, etc.
│   ├── placement/
│   │   ├── mod.rs
│   │   ├── strategy.rs          # Position algorithms
│   │   ├── distribution.rs      # Multi-needle spacing
│   │   └── tokenizer.rs         # tiktoken-rs integration
│   ├── test_types/
│   │   ├── mod.rs
│   │   ├── position_sweep.rs
│   │   ├── multi_needle.rs
│   │   ├── reasoning.rs
│   │   ├── context_scaling.rs
│   │   └── matrix.rs
│   └── output/
│       ├── mod.rs
│       ├── json.rs
│       ├── jsonl.rs
│       ├── text.rs
│       ├── openai.rs
│       ├── anthropic.rs
│       └── generic.rs
└── tests/
```

---

## CLI Interface

```bash
# Initialize config
ash init --template full config.toml

# Generate test suite
ash generate -c config.toml -o ./tests --format jsonl,openai,anthropic

# Quick single test
ash quick \
    --needle "The secret code is ALPHA-7842" \
    --answer "ALPHA-7842" \
    --question "What is the secret code?" \
    --haystack-type narrative \
    --context-length 8192 \
    --position 0.5

# Multi-hop reasoning test
ash generate -c config.toml \
    --test-type reasoning \
    --needle-complexity multi_hop \
    --format jsonl

# Position sweep with edge focus (attention sink test)
ash generate -c config.toml \
    --test-type position_sweep \
    --positions edge_focused \
    --format openai

# Validate config
ash validate config.toml --show-resolved
```

---

## Configuration Schema (TOML)

```toml
seed = 42

[haystack]
# "narrative", "technical", "code", "structured", "mixed", "corpus"
source = "narrative"

# For code type
[haystack.code]
languages = ["python", "rust", "javascript"]
style = "functions"  # "functions", "classes", "mixed"

# For corpus loading
[haystack.corpus]
paths = ["./my_documents/"]
file_types = ["txt", "md", "py"]

# For mixed mode
[haystack.mix]
narrative = 0.4
technical = 0.3
code = 0.2
structured = 0.1

[needles]
complexity = "multi_hop"  # "simple", "multi_hop", "temporal", "computation"
retrieval_question = "What is the final location of the ball?"

[needles.template]
type = "multi_hop"
chain_length = 3
# Generates: "John picked up the ball. John went to the kitchen. John gave the ball to Mary."

[needles.simple]
template = "The secret code is {VALUE}."
value_type = "alphanumeric"
value_length = 8

[test]
type = "position_sweep"  # or "multi_needle", "reasoning", "context_scaling", "matrix"
tokenizer = "cl100k_base"

[test.positions]
preset = "edge_focused"  # For attention sink testing
# Or custom:
# method = "linear_intervals"
# min = 0.0
# max = 1.0
# count = 21

[test.context_lengths]
base_length = 8192
# For scaling tests:
# multipliers = [0.5, 1.0, 2.0, 4.0]

[output]
directory = "./output"
formats = ["jsonl", "openai", "anthropic"]
include_metadata = true
```

---

## Output Formats

### JSONL (with metadata)
```json
{
  "id": "pos_sweep_003_50pct",
  "test_type": "position_sweep",
  "haystack_type": "narrative",
  "context_length_tokens": 8192,
  "needle_position_percent": 0.5,
  "needle_complexity": "simple",
  "context": "...",
  "question": "What is the secret code?",
  "expected_answer": "ALPHA-7842",
  "needle_text": "The secret code is ALPHA-7842.",
  "seed": 42
}
```

### OpenAI Payload
```json
{
  "model": "gpt-4",
  "messages": [
    {"role": "system", "content": "Answer questions based on the provided context."},
    {"role": "user", "content": "Context:\n...\n\nQuestion: What is the secret code?"}
  ]
}
```

### Anthropic Payload
```json
{
  "model": "claude-sonnet-4-20250514",
  "system": "Answer questions based on the provided context.",
  "messages": [
    {"role": "user", "content": "Context:\n...\n\nQuestion: What is the secret code?"}
  ],
  "max_tokens": 1024
}
```

---

## Key Algorithms

### Position Calculation (from research)

```rust
// Edge-focused for attention sink testing (more samples at 0% and 100%)
fn edge_focused_positions(count: usize) -> Vec<f64> {
    // Beta distribution with alpha=0.5, beta=0.5 approximation
    [0.0, 0.05, 0.1, 0.2, 0.5, 0.8, 0.9, 0.95, 1.0]
}

// Logarithmic spacing (tests attention decay from start)
fn logarithmic_positions(min: f64, max: f64, count: usize) -> Vec<f64> {
    // More granularity near beginning to test StreamingLLM attention sink
}
```

### Multi-hop Needle Generation (BABILong style)

```rust
struct MultiHopChain {
    facts: Vec<Fact>,       // ["John has ball", "John goes to kitchen", ...]
    positions: Vec<f64>,    // Where each fact is placed
    final_question: String, // "Where is the ball?"
    expected_answer: String // "kitchen"
}
```

---

## Dependencies

```toml
[dependencies]
clap = { version = "4.4", features = ["derive"] }
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
toml = "0.8"
tiktoken-rs = "0.7"
lipsum = "0.9"
uuid = { version = "1.0", features = ["v4"] }
rand = "0.8"
rand_chacha = "0.3"
anyhow = "1.0"
thiserror = "1.0"
chrono = "0.4"
indicatif = "0.17"
walkdir = "2.4"
```

---

## Detailed Implementation Steps

### Phase 1: Project Scaffold & CLI (Files: 6)

**Step 1.1: Initialize project**
```bash
cargo new attention-sink-harness
cd attention-sink-harness
```

**Step 1.2: Create `Cargo.toml`** with all dependencies listed above

**Step 1.3: Create `src/cli/args.rs`**
```rust
// Define CLI structure with clap derive
#[derive(Parser)]
#[command(name = "ash", version, about = "Attention Sink Harness")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,

    #[arg(short, long, global = true)]
    pub config: Option<PathBuf>,

    #[arg(long, global = true)]
    pub seed: Option<u64>,

    #[arg(short, long, action = ArgAction::Count, global = true)]
    pub verbose: u8,
}

#[derive(Subcommand)]
pub enum Command {
    Generate(GenerateArgs),
    Quick(QuickArgs),
    Validate(ValidateArgs),
    Init(InitArgs),
}

#[derive(Args)]
pub struct GenerateArgs {
    #[arg(short, long, default_value = "./output")]
    pub output: PathBuf,

    #[arg(short, long, value_delimiter = ',', default_value = "jsonl")]
    pub format: Vec<OutputFormat>,

    #[arg(long)]
    pub dry_run: bool,
}
// ... QuickArgs, ValidateArgs, InitArgs
```

**Step 1.4: Create `src/cli/commands.rs`**
- Implement `run_generate()`, `run_quick()`, `run_validate()`, `run_init()`
- Each returns `Result<(), anyhow::Error>`

**Step 1.5: Create `src/config/schema.rs`**
```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub seed: Option<u64>,
    pub haystack: HaystackConfig,
    pub needles: NeedleConfig,
    pub test: TestConfig,
    pub output: OutputConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HaystackConfig {
    pub source: HaystackSource,
    #[serde(default)]
    pub corpus: Option<CorpusConfig>,
    #[serde(default)]
    pub code: Option<CodeConfig>,
    #[serde(default)]
    pub mix: Option<MixConfig>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HaystackSource {
    Narrative,
    Technical,
    Code,
    Structured,
    Mixed,
    Corpus,
}
// ... remaining config structs
```

**Step 1.6: Create `src/config/mod.rs`**
- `pub fn load(path: &Path) -> Result<Config>`
- `pub fn validate(config: &Config) -> Result<()>`
- `pub fn merge_cli_overrides(config: &mut Config, args: &GenerateArgs)`

**Step 1.7: Create `src/main.rs`**
```rust
use clap::Parser;
mod cli;
mod config;

fn main() -> anyhow::Result<()> {
    let cli = cli::args::Cli::parse();

    match cli.command {
        Command::Generate(args) => cli::commands::run_generate(args, cli.config, cli.seed),
        Command::Quick(args) => cli::commands::run_quick(args, cli.seed),
        Command::Validate(args) => cli::commands::run_validate(args),
        Command::Init(args) => cli::commands::run_init(args),
    }
}
```

**Checkpoint 1**: `cargo build` succeeds, `ash --help` shows all commands

---

### Phase 2: Narrative Haystack Generation (Files: 3)

**Step 2.1: Create `src/haystack/mod.rs`**
```rust
pub mod narrative;
pub mod corpus;

pub trait HaystackGenerator {
    fn generate(&mut self, target_tokens: usize) -> Result<String>;
    fn name(&self) -> &'static str;
}
```

**Step 2.2: Create `src/haystack/narrative.rs`**
```rust
use lipsum::lipsum_words_with_rng;

pub struct NarrativeGenerator {
    rng: StdRng,
    style: NarrativeStyle,
}

pub enum NarrativeStyle {
    Lorem,           // lipsum
    Markov,          // simple markov chain from seed text
    Paragraphs,      // structured paragraphs with transitions
}

impl HaystackGenerator for NarrativeGenerator {
    fn generate(&mut self, target_tokens: usize) -> Result<String> {
        // 1. Estimate words needed (tokens ≈ words * 1.3 for English)
        let estimated_words = (target_tokens as f64 / 1.3) as usize;

        // 2. Generate in chunks, checking token count
        let mut text = String::new();
        let mut current_tokens = 0;

        while current_tokens < target_tokens {
            let chunk = lipsum_words_with_rng(&mut self.rng, 100);
            text.push_str(&chunk);
            text.push(' ');
            current_tokens = count_tokens(&text)?;
        }

        // 3. Trim to exact token count at sentence boundary
        Ok(trim_to_tokens(&text, target_tokens)?)
    }
}
```

**Step 2.3: Create `src/haystack/corpus.rs`**
```rust
pub struct CorpusGenerator {
    documents: Vec<String>,
    rng: StdRng,
}

impl CorpusGenerator {
    pub fn load(paths: &[PathBuf], file_types: &[String]) -> Result<Self> {
        // Walk directories, filter by extension, load text
    }
}

impl HaystackGenerator for CorpusGenerator {
    fn generate(&mut self, target_tokens: usize) -> Result<String> {
        // Select random documents, concatenate to target length
    }
}
```

**Checkpoint 2**: Can generate 8192-token narrative haystack

---

### Phase 3: Simple Needle & Position Sweep (Files: 5)

**Step 3.1: Create `src/placement/tokenizer.rs`**
```rust
use tiktoken_rs::cl100k_base;

pub struct Tokenizer {
    bpe: CoreBPE,
}

impl Tokenizer {
    pub fn new(model: TokenizerModel) -> Result<Self> {
        let bpe = match model {
            TokenizerModel::Cl100kBase => cl100k_base()?,
            TokenizerModel::O200kBase => o200k_base()?,
            // ...
        };
        Ok(Self { bpe })
    }

    pub fn count_tokens(&self, text: &str) -> usize {
        self.bpe.encode_with_special_tokens(text).len()
    }

    pub fn token_to_char_boundary(&self, text: &str, token_pos: usize) -> usize {
        // Encode text, take first N tokens, decode back, return length
        let tokens = self.bpe.encode_with_special_tokens(text);
        let prefix_tokens = &tokens[..token_pos.min(tokens.len())];
        self.bpe.decode(prefix_tokens.to_vec()).unwrap_or_default().len()
    }
}
```

**Step 3.2: Create `src/placement/strategy.rs`**
```rust
pub struct PlacementStrategy {
    tokenizer: Tokenizer,
}

impl PlacementStrategy {
    pub fn calculate_positions(config: &PositionConfig) -> Vec<f64> {
        match &config.preset {
            Some(preset) => Self::preset_positions(preset),
            None => Self::custom_positions(&config.method.unwrap()),
        }
    }

    fn preset_positions(preset: &PositionPreset) -> Vec<f64> {
        match preset {
            PositionPreset::Standard => vec![0.0, 0.25, 0.5, 0.75, 1.0],
            PositionPreset::Dense => (0..=10).map(|i| i as f64 / 10.0).collect(),
            PositionPreset::EdgeFocused => vec![0.0, 0.05, 0.1, 0.2, 0.5, 0.8, 0.9, 0.95, 1.0],
            PositionPreset::MiddleFocused => vec![0.0, 0.25, 0.4, 0.45, 0.5, 0.55, 0.6, 0.75, 1.0],
            PositionPreset::Logarithmic => Self::logarithmic_positions(0.0, 1.0, 10),
        }
    }

    fn logarithmic_positions(min: f64, max: f64, count: usize) -> Vec<f64> {
        // More samples near 0 (attention sink) and near 1 (recency)
        (0..count).map(|i| {
            let t = i as f64 / (count - 1) as f64;
            // Use sinh for symmetric edge weighting
            let x = 2.0 * t - 1.0; // -1 to 1
            (x.sinh() / 1.0_f64.sinh() + 1.0) / 2.0 * (max - min) + min
        }).collect()
    }

    pub fn find_insertion_point(
        &self,
        haystack: &str,
        position_percent: f64,
        needle_tokens: usize,
    ) -> InsertionPoint {
        let total_tokens = self.tokenizer.count_tokens(haystack);
        let available = total_tokens.saturating_sub(needle_tokens);
        let target_token = (available as f64 * position_percent) as usize;

        // Convert to char position
        let char_pos = self.tokenizer.token_to_char_boundary(haystack, target_token);

        // Find nearest sentence boundary
        let boundary = self.find_sentence_boundary(haystack, char_pos);

        InsertionPoint {
            char_position: boundary,
            token_position: target_token,
            actual_percent: target_token as f64 / total_tokens as f64,
        }
    }

    fn find_sentence_boundary(&self, text: &str, target: usize) -> usize {
        // Search ±100 chars for .!? followed by space/newline
        let start = target.saturating_sub(100);
        let end = (target + 100).min(text.len());

        let search = &text[start..end];
        let mut best = target;
        let mut best_dist = usize::MAX;

        for (i, _) in search.match_indices(&['.', '!', '?']) {
            let abs_pos = start + i + 1;
            let dist = (abs_pos as isize - target as isize).unsigned_abs();
            if dist < best_dist {
                // Check next char is space or newline
                if text.get(abs_pos..abs_pos+1).map(|c| c == " " || c == "\n").unwrap_or(true) {
                    best = abs_pos;
                    best_dist = dist;
                }
            }
        }
        best
    }
}

pub struct InsertionPoint {
    pub char_position: usize,
    pub token_position: usize,
    pub actual_percent: f64,
}
```

**Step 3.3: Create `src/needle/simple.rs`**
```rust
pub struct SimpleNeedle {
    pub template: String,      // "The secret code is {VALUE}."
    pub value_type: ValueType,
    pub value_length: Option<usize>,
}

impl SimpleNeedle {
    pub fn resolve(&self, rng: &mut StdRng) -> ResolvedNeedle {
        let value = self.generate_value(rng);
        let text = self.template.replace("{VALUE}", &value);

        ResolvedNeedle {
            id: format!("simple_{}", &value[..8.min(value.len())]),
            text,
            expected_answer: value,
        }
    }

    fn generate_value(&self, rng: &mut StdRng) -> String {
        let len = self.value_length.unwrap_or(8);
        match self.value_type {
            ValueType::Uuid => Uuid::new_v4().to_string(),
            ValueType::Alphanumeric => {
                (0..len).map(|_| {
                    let idx = rng.gen_range(0..36);
                    if idx < 10 { (b'0' + idx) as char }
                    else { (b'A' + idx - 10) as char }
                }).collect()
            }
            ValueType::Numeric => {
                (0..len).map(|_| rng.gen_range(0..10).to_string()).collect()
            }
            ValueType::Word => {
                // Pick from a list of memorable words
                WORD_LIST[rng.gen_range(0..WORD_LIST.len())].to_string()
            }
        }
    }
}

pub struct ResolvedNeedle {
    pub id: String,
    pub text: String,
    pub expected_answer: String,
}
```

**Step 3.4: Create `src/needle/value_gen.rs`**
```rust
pub const WORD_LIST: &[&str] = &[
    "QUANTUM", "NEBULA", "PHOENIX", "CIPHER", "PRISM",
    "ECLIPSE", "VECTOR", "SIGMA", "DELTA", "OMEGA",
    // ... 50+ memorable words
];

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ValueType {
    Uuid,
    Alphanumeric,
    Numeric,
    Word,
    CustomSet { values: Vec<String> },
}
```

**Step 3.5: Create `src/test_types/position_sweep.rs`**
```rust
pub struct PositionSweepGenerator {
    config: Config,
    haystack_gen: Box<dyn HaystackGenerator>,
    placement: PlacementStrategy,
    rng: StdRng,
}

impl PositionSweepGenerator {
    pub fn generate(&mut self) -> Result<Vec<TestCase>> {
        let positions = PlacementStrategy::calculate_positions(&self.config.test.positions);
        let context_length = self.config.test.context_lengths.base_length;

        let mut test_cases = Vec::with_capacity(positions.len());

        for (idx, &pos_percent) in positions.iter().enumerate() {
            // 1. Generate fresh haystack
            let haystack = self.haystack_gen.generate(context_length)?;

            // 2. Resolve needle with new random value
            let needle = SimpleNeedle::from_config(&self.config.needles)
                .resolve(&mut self.rng);

            // 3. Calculate insertion point
            let needle_tokens = self.placement.tokenizer.count_tokens(&needle.text);
            let insertion = self.placement.find_insertion_point(
                &haystack, pos_percent, needle_tokens
            );

            // 4. Insert needle
            let context = self.insert_needle(&haystack, &needle.text, insertion.char_position);

            // 5. Build test case
            test_cases.push(TestCase {
                id: format!("pos_sweep_{:03}_{:.0}pct", idx, pos_percent * 100.0),
                metadata: TestCaseMetadata {
                    test_type: "position_sweep".into(),
                    haystack_type: self.haystack_gen.name().into(),
                    context_length_tokens: self.placement.tokenizer.count_tokens(&context),
                    context_length_chars: context.len(),
                    needle_position_percent: insertion.actual_percent,
                    needle_position_tokens: insertion.token_position,
                    needle_id: needle.id.clone(),
                    needle_text: needle.text.clone(),
                    seed: self.config.seed,
                    generated_at: chrono::Utc::now().to_rfc3339(),
                },
                context,
                question: self.config.needles.retrieval_question.clone(),
                expected_answer: needle.expected_answer,
            });
        }

        Ok(test_cases)
    }

    fn insert_needle(&self, haystack: &str, needle: &str, pos: usize) -> String {
        let (before, after) = haystack.split_at(pos.min(haystack.len()));
        format!("{}\n\n{}\n\n{}", before.trim_end(), needle, after.trim_start())
    }
}
```

**Checkpoint 3**: Can generate 5 test cases at positions [0%, 25%, 50%, 75%, 100%]

---

### Phase 4: Output Formats (Files: 4)

**Step 4.1: Create `src/output/mod.rs`**
```rust
pub mod json;
pub mod jsonl;
pub mod openai;
pub mod anthropic;
pub mod generic;

pub trait OutputWriter {
    fn write(&self, test_cases: &[TestCase], output_dir: &Path) -> Result<()>;
    fn extension(&self) -> &'static str;
}

pub fn get_writer(format: OutputFormat) -> Box<dyn OutputWriter> {
    match format {
        OutputFormat::Json => Box::new(json::JsonWriter::new(true)),
        OutputFormat::Jsonl => Box::new(jsonl::JsonlWriter),
        OutputFormat::OpenAi => Box::new(openai::OpenAiWriter::new("gpt-4")),
        OutputFormat::Anthropic => Box::new(anthropic::AnthropicWriter::new("claude-sonnet-4-20250514")),
        OutputFormat::Generic => Box::new(generic::GenericWriter),
    }
}
```

**Step 4.2: Create `src/output/jsonl.rs`**
```rust
pub struct JsonlWriter;

impl OutputWriter for JsonlWriter {
    fn write(&self, test_cases: &[TestCase], output_dir: &Path) -> Result<()> {
        let path = output_dir.join("test_suite.jsonl");
        let file = File::create(&path)?;
        let mut writer = BufWriter::new(file);

        for case in test_cases {
            serde_json::to_writer(&mut writer, case)?;
            writeln!(writer)?;
        }

        Ok(())
    }

    fn extension(&self) -> &'static str { "jsonl" }
}
```

**Step 4.3: Create `src/output/openai.rs`**
```rust
#[derive(Serialize)]
pub struct OpenAiPayload {
    pub model: String,
    pub messages: Vec<OpenAiMessage>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_tokens: Option<usize>,
}

#[derive(Serialize)]
pub struct OpenAiMessage {
    pub role: String,
    pub content: String,
}

pub struct OpenAiWriter {
    model: String,
}

impl OutputWriter for OpenAiWriter {
    fn write(&self, test_cases: &[TestCase], output_dir: &Path) -> Result<()> {
        let dir = output_dir.join("openai");
        fs::create_dir_all(&dir)?;

        for case in test_cases {
            let payload = OpenAiPayload {
                model: self.model.clone(),
                messages: vec![
                    OpenAiMessage {
                        role: "system".into(),
                        content: "Answer questions based on the provided context. Be concise.".into(),
                    },
                    OpenAiMessage {
                        role: "user".into(),
                        content: format!(
                            "Context:\n{}\n\nQuestion: {}",
                            case.context, case.question
                        ),
                    },
                ],
                max_tokens: Some(256),
            };

            let path = dir.join(format!("{}.json", case.id));
            let file = File::create(&path)?;
            serde_json::to_writer_pretty(file, &payload)?;
        }

        Ok(())
    }
}
```

**Step 4.4: Create `src/output/anthropic.rs`**
```rust
#[derive(Serialize)]
pub struct AnthropicPayload {
    pub model: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub system: Option<String>,
    pub messages: Vec<AnthropicMessage>,
    pub max_tokens: usize,
}

#[derive(Serialize)]
pub struct AnthropicMessage {
    pub role: String,
    pub content: String,
}

pub struct AnthropicWriter {
    model: String,
}

impl OutputWriter for AnthropicWriter {
    fn write(&self, test_cases: &[TestCase], output_dir: &Path) -> Result<()> {
        let dir = output_dir.join("anthropic");
        fs::create_dir_all(&dir)?;

        for case in test_cases {
            let payload = AnthropicPayload {
                model: self.model.clone(),
                system: Some("Answer questions based on the provided context. Be concise.".into()),
                messages: vec![AnthropicMessage {
                    role: "user".into(),
                    content: format!(
                        "Context:\n{}\n\nQuestion: {}",
                        case.context, case.question
                    ),
                }],
                max_tokens: 256,
            };

            let path = dir.join(format!("{}.json", case.id));
            let file = File::create(&path)?;
            serde_json::to_writer_pretty(file, &payload)?;
        }

        Ok(())
    }
}
```

**Checkpoint 4**: Can output test suite in JSONL + OpenAI + Anthropic formats

---

### Phase 5: Additional Haystack Types (Files: 3)

**Step 5.1: Create `src/haystack/technical.rs`**
```rust
pub struct TechnicalGenerator {
    rng: StdRng,
    domain: TechnicalDomain,
}

pub enum TechnicalDomain {
    Documentation,  // API docs, READMEs
    Academic,       // Paper-like prose
    Manual,         // Technical manuals
}

impl HaystackGenerator for TechnicalGenerator {
    fn generate(&mut self, target_tokens: usize) -> Result<String> {
        // Generate structured technical prose:
        // - Headings (##, ###)
        // - Bullet points
        // - Code snippets (``` blocks)
        // - Parameter lists
        // - Cross-references

        let mut sections = Vec::new();
        let tokens_per_section = target_tokens / 5;

        for i in 0..5 {
            let heading = self.generate_heading();
            let body = self.generate_technical_body(tokens_per_section);
            sections.push(format!("## {}\n\n{}", heading, body));
        }

        Ok(sections.join("\n\n"))
    }
}
```

**Step 5.2: Create `src/haystack/code.rs`**
```rust
pub struct CodeGenerator {
    rng: StdRng,
    languages: Vec<Language>,
    style: CodeStyle,
}

pub enum Language { Python, Rust, JavaScript, Go, TypeScript }
pub enum CodeStyle { Functions, Classes, Mixed }

impl HaystackGenerator for CodeGenerator {
    fn generate(&mut self, target_tokens: usize) -> Result<String> {
        let mut code = String::new();
        let mut current_tokens = 0;

        while current_tokens < target_tokens {
            let lang = &self.languages[self.rng.gen_range(0..self.languages.len())];
            let snippet = self.generate_snippet(lang);
            code.push_str(&snippet);
            code.push_str("\n\n");
            current_tokens = count_tokens(&code)?;
        }

        Ok(trim_to_tokens(&code, target_tokens)?)
    }

    fn generate_snippet(&mut self, lang: &Language) -> String {
        match lang {
            Language::Python => self.generate_python_function(),
            Language::Rust => self.generate_rust_function(),
            Language::JavaScript => self.generate_js_function(),
            // ...
        }
    }

    fn generate_python_function(&mut self) -> String {
        let name = self.random_function_name();
        let params = self.random_params(2..5);
        let body = self.random_body_lines(3..10);

        format!(
            "def {}({}):\n    \"\"\"{}\"\"\"\n{}",
            name,
            params.join(", "),
            self.random_docstring(),
            body.iter().map(|l| format!("    {}", l)).collect::<Vec<_>>().join("\n")
        )
    }
}
```

**Step 5.3: Create `src/haystack/structured.rs`**
```rust
pub struct StructuredGenerator {
    rng: StdRng,
    format: StructuredFormat,
}

pub enum StructuredFormat { Json, Xml, Yaml, Toml, Csv }

impl HaystackGenerator for StructuredGenerator {
    fn generate(&mut self, target_tokens: usize) -> Result<String> {
        match self.format {
            StructuredFormat::Json => self.generate_json(target_tokens),
            StructuredFormat::Xml => self.generate_xml(target_tokens),
            // ...
        }
    }

    fn generate_json(&mut self, target_tokens: usize) -> Result<String> {
        // Generate nested JSON objects with:
        // - Random keys (realistic names like "user_id", "created_at")
        // - Various value types (strings, numbers, booleans, arrays, nested objects)
        // - Realistic structure (users, products, events, configs)

        let mut root = json!({});
        // Build up JSON until target token count
        Ok(serde_json::to_string_pretty(&root)?)
    }
}
```

**Checkpoint 5**: Can generate technical, code, and structured haystacks

---

### Phase 6: Multi-hop & Temporal Needles (Files: 3)

**Step 6.1: Create `src/needle/multi_hop.rs`**
```rust
/// BABILong-style fact chains
pub struct MultiHopNeedle {
    pub chain_length: usize,
    pub entities: Vec<String>,
    pub locations: Vec<String>,
    pub objects: Vec<String>,
}

impl MultiHopNeedle {
    pub fn resolve(&self, rng: &mut StdRng) -> MultiHopChain {
        // Generate a chain like:
        // Fact 1: "John picked up the red ball."
        // Fact 2: "John went to the kitchen."
        // Fact 3: "John put down the red ball."
        // Question: "Where is the red ball?"
        // Answer: "kitchen"

        let entity = self.entities.choose(rng).unwrap();
        let object = self.objects.choose(rng).unwrap();
        let final_location = self.locations.choose(rng).unwrap();

        let mut facts = Vec::new();
        let mut current_location = self.locations.choose(rng).unwrap();

        // Build chain
        facts.push(format!("{} picked up the {}.", entity, object));

        for _ in 1..self.chain_length - 1 {
            let new_location = self.locations.choose(rng).unwrap();
            facts.push(format!("{} went to the {}.", entity, new_location));
            current_location = new_location;
        }

        facts.push(format!("{} went to the {}.", entity, final_location));
        facts.push(format!("{} put down the {}.", entity, object));

        MultiHopChain {
            facts,
            question: format!("Where is the {}?", object),
            expected_answer: final_location.clone(),
        }
    }
}

pub struct MultiHopChain {
    pub facts: Vec<String>,
    pub question: String,
    pub expected_answer: String,
}
```

**Step 6.2: Create `src/needle/temporal.rs`**
```rust
/// LooGLE-style timeline reconstruction
pub struct TemporalNeedle {
    pub event_count: usize,
    pub event_templates: Vec<String>,
}

impl TemporalNeedle {
    pub fn resolve(&self, rng: &mut StdRng) -> TemporalChain {
        // Generate events with timestamps:
        // "At 9:00 AM, the system initialized."
        // "At 9:15 AM, user login detected."
        // "At 9:30 AM, database query executed."
        // Question: "What happened after user login?"
        // Answer: "database query executed"

        let mut events = Vec::new();
        let mut time = NaiveTime::from_hms(9, 0, 0);

        for _ in 0..self.event_count {
            let template = self.event_templates.choose(rng).unwrap();
            let event = self.fill_template(template, rng);
            events.push(TimedEvent {
                time: time.format("%H:%M").to_string(),
                description: event,
            });
            time += Duration::minutes(rng.gen_range(5..30));
        }

        // Generate question about sequence
        let pivot_idx = rng.gen_range(0..events.len() - 1);
        let question = format!("What happened after {}?", events[pivot_idx].description);
        let answer = events[pivot_idx + 1].description.clone();

        TemporalChain { events, question, expected_answer: answer }
    }
}
```

**Step 6.3: Create `src/test_types/reasoning.rs`**
```rust
pub struct ReasoningTestGenerator {
    config: Config,
    haystack_gen: Box<dyn HaystackGenerator>,
    placement: PlacementStrategy,
    rng: StdRng,
}

impl ReasoningTestGenerator {
    pub fn generate(&mut self) -> Result<Vec<TestCase>> {
        let positions = PlacementStrategy::calculate_positions(&self.config.test.positions);

        let mut test_cases = Vec::new();

        for (idx, &pos) in positions.iter().enumerate() {
            // 1. Generate haystack
            let haystack = self.haystack_gen.generate(
                self.config.test.context_lengths.base_length
            )?;

            // 2. Generate multi-hop chain
            let chain = MultiHopNeedle::from_config(&self.config.needles)
                .resolve(&mut self.rng);

            // 3. Distribute facts throughout haystack
            let context = self.distribute_facts(&haystack, &chain.facts, pos)?;

            test_cases.push(TestCase {
                id: format!("reasoning_{:03}_{:.0}pct", idx, pos * 100.0),
                metadata: TestCaseMetadata {
                    test_type: "multi_hop_reasoning".into(),
                    needle_complexity: "multi_hop".into(),
                    // ... additional metadata for fact positions
                },
                context,
                question: chain.question,
                expected_answer: chain.expected_answer,
            });
        }

        Ok(test_cases)
    }

    fn distribute_facts(&self, haystack: &str, facts: &[String], base_pos: f64) -> Result<String> {
        // Distribute facts around base_pos with small offsets
        // e.g., if base_pos=0.5 and 3 facts: place at 0.4, 0.5, 0.6
        let spread = 0.2; // 20% spread
        let step = spread / (facts.len() - 1) as f64;

        let mut result = haystack.to_string();
        for (i, fact) in facts.iter().enumerate().rev() {
            let pos = base_pos - spread/2.0 + step * i as f64;
            let insertion = self.placement.find_insertion_point(&result, pos, 0);
            result = self.insert_at(&result, fact, insertion.char_position);
        }

        Ok(result)
    }
}
```

**Checkpoint 6**: Can generate multi-hop reasoning and temporal tests

---

### Phase 7: Built-in Corpus & Polish (Files: 5+)

**Step 7.1: Create corpus files**
- `corpus/narrative/pg19_sample.txt` - 50K tokens of public domain fiction
- `corpus/technical/api_docs.txt` - Sample API documentation
- `corpus/code/python_samples.py` - Python code samples
- `corpus/code/rust_samples.rs` - Rust code samples
- `corpus/structured/sample.json` - Sample JSON data

**Step 7.2: Embed corpus at compile time**
```rust
// src/corpus.rs
pub const NARRATIVE_CORPUS: &str = include_str!("../corpus/narrative/pg19_sample.txt");
pub const TECHNICAL_CORPUS: &str = include_str!("../corpus/technical/api_docs.txt");
pub const PYTHON_SAMPLES: &str = include_str!("../corpus/code/python_samples.py");
// ...
```

**Step 7.3: Add progress indicators**
```rust
// In test generation
let pb = ProgressBar::new(positions.len() as u64);
pb.set_style(ProgressStyle::default_bar()
    .template("{spinner:.green} [{bar:40.cyan/blue}] {pos}/{len} ({eta})")?);

for pos in positions {
    // ... generate test case
    pb.inc(1);
}
pb.finish_with_message("Generation complete");
```

**Step 7.4: Add `ash init` templates**
```rust
// src/cli/commands.rs
pub fn run_init(args: InitArgs) -> Result<()> {
    let template = match args.template {
        ConfigTemplate::Basic => include_str!("../templates/basic.toml"),
        ConfigTemplate::MultiHop => include_str!("../templates/multi_hop.toml"),
        ConfigTemplate::ContextScaling => include_str!("../templates/scaling.toml"),
        ConfigTemplate::Full => include_str!("../templates/full.toml"),
    };

    fs::write(&args.output, template)?;
    println!("Created config: {}", args.output.display());
    Ok(())
}
```

**Step 7.5: Write tests**
```rust
// tests/integration/position_test.rs
#[test]
fn test_position_sweep_generates_correct_count() {
    let config = Config::from_str(BASIC_CONFIG).unwrap();
    let mut gen = PositionSweepGenerator::new(config).unwrap();
    let cases = gen.generate().unwrap();
    assert_eq!(cases.len(), 5); // standard preset
}

#[test]
fn test_needle_appears_at_expected_position() {
    // Generate single test at 50%
    // Verify needle text appears in middle third of context
}

#[test]
fn test_output_formats_valid() {
    // Generate test suite
    // Parse each output format
    // Verify structure matches schema
}
```

**Final Checkpoint**: All tests pass, `cargo build --release` succeeds

---

## Verification Plan

### Unit Tests
```bash
cargo test
```

| Test | Validates |
|------|-----------|
| `test_position_presets` | All 5 presets return correct percentages |
| `test_logarithmic_spacing` | Edge-weighted distribution correct |
| `test_tokenizer_accuracy` | Token counts match tiktoken-rs reference |
| `test_sentence_boundary` | Insertion finds nearest `.!?` boundary |
| `test_simple_needle_resolve` | Template substitution + value generation |
| `test_multi_hop_chain` | Fact chain generates valid question/answer |
| `test_temporal_ordering` | Events maintain chronological order |

### Integration Tests
```bash
cargo test --test integration
```

| Test | Validates |
|------|-----------|
| `test_position_sweep_e2e` | Generates correct number of test cases |
| `test_needle_at_position` | Needle appears within ±5% of target position |
| `test_output_jsonl_valid` | Each line parses as valid JSON |
| `test_output_openai_schema` | Matches OpenAI Chat API schema |
| `test_output_anthropic_schema` | Matches Anthropic Messages API schema |
| `test_reproducibility` | Same seed → identical output |

### Manual Verification Checklist

1. **Basic functionality**
   ```bash
   ash init --template basic config.toml
   ash generate -c config.toml -o ./test_output --format jsonl
   cat ./test_output/test_suite.jsonl | jq -s 'length'  # Should be 5
   ```

2. **Needle position verification**
   ```bash
   # Extract first test case, verify needle position
   head -1 ./test_output/test_suite.jsonl | jq '.needle_position_percent'
   # Should be ~0.0 (first position)

   # Verify needle text appears in context
   head -1 ./test_output/test_suite.jsonl | jq -r '.context' | grep -o "secret code"
   ```

3. **API format validation**
   ```bash
   # Test OpenAI format with curl (dry run)
   cat ./test_output/openai/pos_sweep_000_0pct.json | \
     jq '.messages | length'  # Should be 2 (system + user)

   # Test Anthropic format
   cat ./test_output/anthropic/pos_sweep_000_0pct.json | \
     jq 'has("system") and has("messages")'  # Should be true
   ```

4. **Live API test (optional)**
   ```bash
   # Actually call API to verify format works
   curl https://api.openai.com/v1/chat/completions \
     -H "Authorization: Bearer $OPENAI_API_KEY" \
     -H "Content-Type: application/json" \
     -d @./test_output/openai/pos_sweep_002_50pct.json
   ```

5. **Different haystack types**
   ```bash
   # Test each haystack type generates without error
   for type in narrative technical code structured; do
     ash quick --needle "test" --answer "test" --question "test?" \
       --haystack-type $type --context-length 4096 --format json
   done
   ```

6. **Multi-hop reasoning**
   ```bash
   ash generate -c multi_hop_config.toml -o ./reasoning_tests --format jsonl
   # Verify facts are distributed (check metadata.fact_positions)
   head -1 ./reasoning_tests/test_suite.jsonl | jq '.metadata.fact_positions'
   ```

---

## Research Sources

- [StreamingLLM Paper](https://arxiv.org/abs/2309.17453) - Attention sinks
- [Lost in the Middle (Liu et al.)](https://arxiv.org/abs/2307.03172) - U-shaped retrieval
- [Needle in Haystack (Kamradt)](https://github.com/gkamradt/LLMTest_NeedleInAHaystack) - Original benchmark
- [BABILong](https://github.com/booydar/babilong) - Multi-hop reasoning, NeurIPS 2024
- [NeedleBench](https://opencompass.readthedocs.io/en/latest/advanced_guides/needleinahaystack_eval.html) - OpenCompass framework
- [L-Eval](https://github.com/OpenLMLab/LEval) - ACL 2024 Outstanding Paper
- [LooGLE](https://github.com/bigai-nlco/LooGLE) - Long dependency tasks, ACL 2024
