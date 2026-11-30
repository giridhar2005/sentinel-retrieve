"""Ablation matrix runner (placeholder orchestrator)."""

from __future__ import annotations

VARIANTS = [
    "dense-only",
    "sparse-only",
    "hybrid-rrf",
    "hybrid+rerank",
    "agentic",
    "quantized",
]

if __name__ == "__main__":
    for v in VARIANTS:
        print(f"variant={v}: run with corresponding config")