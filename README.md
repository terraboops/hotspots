# Attention Sink Harness (ASH)

**Attention Sink Harness** is a comprehensive tool for evaluating and benchmarking large language models' attention mechanisms and information retrieval capabilities. It enables researchers and engineers to systematically test how well LLMs can locate and retrieve information from context, especially when that information is strategically positioned or hidden in complex text structures.

[![GitHub](https://img.shields.io/github/license/anomalyco/attention-sink-harness)](https://github.com/anomalyco/attention-sink-harness/blob/master/LICENSE)
[![GitHub Stars](https://img.shields.io/github/stars/anomalyco/attention-sink-harness)](https://github.com/anomalyco/attention-sink-harness/stargazers)
[![Rust](https://img.shields.io/badge/Rust-1.93-blue)](https://doc.rust-lang.org/stable/book/)
[![Build Status](https://img.shields.io/github/actions/workflow/status/anomalyco/attention-sink-harness/main.yml)](https://github.com/anomalyco/attention-sink-harness/actions)

## 🌟 Features

- **Multi-Test Types**: Position Sweep, Multi-Needle, Reasoning, Context Scaling, Matrix
- **Flexible Haystack Generation**: Narrative, Technical, Code, Structured, Corpus
- **Advanced Needle Placement**: Supports multiple needle types and placement strategies
- **Multi-Format Output**: JSONL, OpenAI, Anthropic, Generic formats
- **Configurable Positioning**: Standard, Dense, Edge-Focused, Middle-Focused, Logarithmic
- **Context Scaling Testing**: Test models across different context lengths
- **Comprehensive Validation**: Config file validation and test suite integrity checks

## 📦 Installation

Install with Cargo:
```bash
cargo install attention-sink-harness
```

Or build from source:
```bash
git clone https://github.com/anomalyco/attention-sink-harness.git
cd attention-sink-harness
cargo build --release
```

## 🚀 Quick Start

Generate a test suite with default settings:
```bash
ash generate
```

Run a quick test:
```bash
ash quick --needle "secret_code" --answer "12345678" --question "What is the secret code?"
```

Validate a config file:
```bash
ash validate --config my_config.toml
```

Initialize with a config template:
```bash
ash init --template full --output config.toml
```

## 🛠️ Core Concepts

### Haystack Generation
The Attention Sink Harness creates diverse text contexts that mimic real-world scenarios where information might be embedded in complex structures:
- **Narrative**: Story-driven text with characters, events, and dialogue
- **Technical**: Domain-specific documentation and technical descriptions
- **Code**: Programming snippets and structured code samples
- **Structured**: Tables, lists, and formatted content

### Needle Placement Strategies
Needles are strategically inserted at specific positions within haystacks to test retrieval capabilities:
- **Position Sweep**: Test retrieval at multiple positions in the context
- **Multi-Needle**: Insert multiple pieces of information at different points
- **Temporal**: Test sequential retrieval across time-based information
- **Computation**: Test memory-based reasoning with multi-step chains

### Test Execution Types
- **Position Sweep**: Measure how well models retrieve information at different positions
- **Multi-Needle**: Test simultaneous retrieval of multiple items
- **Reasoning**: Evaluate logical inference across context
- **Context Scaling**: Test performance as context grows
- **Matrix**: Combine multiple dimensions for complex evaluations

## ⚙️ Configuration

The harness uses TOML configuration files to define all aspects of testing:
```toml
seed = 42

[ haystack ]
source = "narrative"  # Options: narrative, technical, code, structured, mixed, corpus

[ needles ]
complexity = "simple" 
retrieval_question = "What is the answer?"

[ test ]
type = "position_sweep"
tokenizer = "cl100k_base"

[test.positions]
preset = "edge_focused"

[test.context_lengths]
base_length = 8192
multipliers = [0.5, 1.0, 2.0, 4.0]

[ output ]
directory = "./output"
formats = ["jsonl", "openai", "anthropic"]
include_metadata = true
```

## 📊 Output Formats

Generated test suites support multiple output formats:
- **JSONL**: Line-delimited JSON for streaming
- **OpenAI**: Compatible with OpenAI's format
- **Anthropic**: Compatible with Anthropic's format
- **Generic**: Human-readable format with individual test cases

## 📊 Benchmark Metrics

The harness generates comprehensive reports including:
- **Retrieval Accuracy**: Percentage of correctly retrieved information
- **Position Sensitivity**: Performance at different needle placements
- **Context Length Impact**: Efficiency across different context sizes
- **Multi-Needle Performance**: Retrieval of multiple items simultaneously
- **Temporal Chain Accuracy**: Sequential logical inference

## 🧪 Usage Examples

### Generate Test Suite with Custom Context
```bash
ash generate --output ./tests --format jsonl,openai
```

### Test with Specific Configuration
```bash
ash generate --config custom_config.toml
```

### Run Quick Evaluation
```bash
ash quick --needle "answer" --answer "correct" --question "What is the answer?" --position 0.75
```

## 📚 Related Research

This tool supports research in:
- **Attention Mechanism Analysis**: Understanding how models process sequential information
- **Context Window Limits**: Determining effective context window sizes for different tasks
- **Information Retrieval**: Testing LLMs' ability to locate embedded information
- **Memory and Reasoning**: Evaluating multi-step logical inference capabilities
- **Model Performance Baselines**: Establishing standard performance metrics

## 🔧 System Requirements

- Rust 1.80+
- At least 4GB of RAM (depending on test suite size)
- Appropriate disk space for test suite generation

## 🤝 Contributing

Contributions are welcome! Please follow the standard GitHub workflow:
1. Fork the repo
2. Create a feature branch
3. Make your changes
4. Submit a pull request

## 📜 License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

## 🙏 Acknowledgments

This tool is designed to support research into language model attention mechanisms and provides a standardized framework for evaluating these capabilities across diverse contexts and test scenarios.

---
*Attention Sink Harness - A tool for comprehensive LLM attention mechanism evaluation*