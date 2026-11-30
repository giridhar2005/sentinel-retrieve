"""Evaluation runner. Queries the SentinelRetrieve REST server."""

from __future__ import annotations

import argparse
import json
import os
import urllib.request
from pathlib import Path

from .metrics import mrr, ndcg_at_k, recall_at_k


def search(server: str, query: str, tenant: str, k: int) -> list[str]:
    url = f"{server}/api/v1/search"
    data = json.dumps({"query": query, "tenant_id": tenant, "k": k}).encode()
    req = urllib.request.Request(url, data=data, headers={"Content-Type": "application/json"})
    try:
        with urllib.request.urlopen(req, timeout=30) as resp:
            body = json.loads(resp.read())
            return [r.get("id", "") for r in body.get("results", [])]
    except Exception as exc:  # noqa: BLE001
        print(f"request failed: {exc}")
        return []


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--server", default=os.getenv("SENTINEL_SERVER", "http://localhost:8080"))
    parser.add_argument("--dataset", default="datasets/hotpotqa_sample.json")
    parser.add_argument("--k", type=int, default=5)
    args = parser.parse_args()

    path = Path(args.dataset)
    if not path.exists():
        print(f"dataset not found: {path}")
        return
    questions = json.loads(path.read_text())
    recalls, mrrs, ndcgs = [], [], []
    for q in questions:
        retrieved = search(args.server, q["question"], q.get("tenant_id", "default"), args.k)
        relevant = set(q.get("relevant_ids", []))
        recalls.append(recall_at_k(retrieved, relevant, args.k))
        mrrs.append(mrr(retrieved, relevant))
        ndcgs.append(ndcg_at_k(retrieved, relevant, args.k))

    n = len(questions) or 1
    print(f"questions={len(questions)}")
    print(f"Recall@{args.k}={sum(recalls)/n:.4f}")
    print(f"MRR={sum(mrrs)/n:.4f}")
    print(f"nDCG@{args.k}={sum(ndcgs)/n:.4f}")


if __name__ == "__main__":
    main()