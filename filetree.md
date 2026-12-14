gt-sim/
│
├── Cargo.toml
├── rust-toolchain.toml
├── rustfmt.toml
├── .gitignore
├── README.md
│
├── crates/
│   │
│   ├── gt-core/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── error.rs
│   │       ├── ids.rs
│   │       │
│   │       └── math/
│   │           ├── mod.rs
│   │           ├── scalar.rs
│   │           ├── vector.rs
│   │           ├── matrix.rs
│   │           ├── probability.rs
│   │           └── payoff.rs
│   │
│   ├── gt-cli/
│   │   └── Cargo.toml
│   │
│   └── gt-gui/
│       └── Cargo.toml
│
├── docs/
│   └── ARCHITECTURE.md
│
├── examples/
│
├── tests/
│
└── benches/
