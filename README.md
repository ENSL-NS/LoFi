# LoFi
A proof-of-concept network filter that uses cached ML decisions to achieve high classification accuracy on encrypted traffic while minimizing inline computational overhead.

Built on a customized fork of [Retina v0.1.0](https://github.com/stanford-esrg/retina/tree/v0.1.0_release) for the runtime and [DPDK](https://www.dpdk.org/)'s bindings, with [ONNX](https://onnx.ai/) for off-the-shelf model inference.


## Abstract 
Application-layer filters are crucial for network traffic analysis tasks such as telemetry, Quality of Experience (QoE) monitoring, and intrusion detection.
Unlike general traffic classification, which assigns applications to flows without strict real-time requirements, filters must operate inline where balancing accuracy and performance is paramount.
Traditional classification techniques based on pattern-matching (port numbers, IP addresses, or TLS SNI) offer low latency but face significant accuracy challenges as traffic becomes increasingly encrypted.
While Machine Learning (ML) models achieve high classification accuracy on encrypted traffic, their computational overhead limits their applicability as inline filters.

You can find more details in our NetSoft'26 research paper : Low-Cost Early Application Filter Based on Cached ML Decisions (DOI: https://doi.org/10.1109/NetSoft70012.2026.11603512)

### Build and run

DPDK 21.08 and Rust must be installed.
Please refer to Retina's install guide [HERE](https://github.com/stanford-esrg/retina/blob/v0.1.0_release/INSTALL.md) for details.

```sh
cargo build --release
sudo  ./target/release/LoFi -config <path/to/config.toml> --features <FEAT> --nb_pkt <NB_PKT> --model_path <path/to/MODEL>
```

Root privileges are required for packet capture.

## Arguments

| Argument | Description |
|---|---|
| `-config <path/to/config.toml>` | Path to the TOML configuration file |
| `--features <FEAT>` | Nprint, Raw or Connection |
| `--nb_pkt <NB_PKT>` | Number of packets per flow used for feature extraction |
| `--model_path <path/to/MODEL>` | Path to the serialised ML model|

### Features 
LoFi comes with three built-in feature extractors, selectable at runtime:

| Feature | Description |
|---|---|
| [Nprint](https://github.com/JohannHugon/nprint-rs) | Standard data representation for network traffic |
| Raw | Raw packet bytes |
| Connection| Flow-level connection statistics |

Custom feature sets can be added by implementing the [LoFeatures trait](src/subscriptions/features.rs).

### Example

```sh
sudo ./target/release/LoFi \
  -config conf/default.toml \
  --features Nprint \
  --nb_pkt 10 \
  --model_path models/Nprint/DT_1.onnx
```
## Repo organisation
```sh
LoFi-rs/ 
├── README.md             # This file
├── Cargo.toml            # Rust package manifest
├── src/ 
│ ├── main.rs             # Application entry point 
│ ├── dpdk-bindings/      # Custom Retina-based DPDK runtime 
│ └── subscriptions/      # Feature extraction modules 
├── models/               # ONNX models 
├── conf/                 # Configuration files 
└── misc/                 # Python tools for train and converts scklearn models
```

## Contributing

This is a research proof of concept, meaning the codebase is functional but clearly improvable.
There is plenty of room for improvement in either structure, performance, or coverage. 
We welcome any help at any level of involvement: remarks, feature requests, or concrete code contributions.

If you spot something, open an issue, good entry points for first-time contributors:
- Code quality and refactoring
- Test coverage
- New feature set implementations
- Fix version dependencies
