"""
SentinelRetrieve Python Client SDK
Zero-dependency, typed client for enterprise hybrid retrieval with multi-tenancy & security gates.
"""

from __future__ import annotations

import json
import urllib.error
import urllib.parse
import urllib.request
from dataclasses import dataclass
from typing import Any, Dict, List, Optional


@dataclass
class SearchHit:
    id: str
    score: float
    text: str
    span: Optional[str] = None


@dataclass
class GuardCheckResult:
    allowed: bool
    risk_score: float
    detected_patterns: List[str]
    reason: Optional[str] = None


class SentinelError(Exception):
    """Base exception for SentinelRetrieve client."""
    pass


class SecurityViolationError(SentinelError):
    """Raised when an adversarial prompt injection or ACL bypass is blocked."""
    pass


class SentinelClient:
    """Production client for SentinelRetrieve."""

    def __init__(
        self,
        base_url: str = "http://localhost:8080",
        tenant_id: str = "default-tenant",
        timeout: float = 10.0,
    ) -> None:
        self.base_url = base_url.rstrip("/")
        self.tenant_id = tenant_id
        self.timeout = timeout

    def _request(
        self,
        method: str,
        path: str,
        data: Optional[Dict[str, Any]] = None,
        tenant_id: Optional[str] = None,
    ) -> Dict[str, Any]:
        url = f"{self.base_url}{path}"
        headers = {
            "Content-Type": "application/json",
            "User-Agent": "sentinel-python-sdk/0.1.0",
            "X-Tenant-ID": tenant_id or self.tenant_id,
        }

        body = json.dumps(data).encode("utf-8") if data is not None else None
        req = urllib.request.Request(url, data=body, headers=headers, method=method)

        try:
            with urllib.request.urlopen(req, timeout=self.timeout) as response:
                return json.loads(response.read().decode("utf-8"))
        except urllib.error.HTTPError as e:
            raw_err = e.read().decode("utf-8")
            if e.code == 403:
                raise SecurityViolationError(f"Security policy violation (403): {raw_err}") from e
            raise SentinelError(f"HTTP {e.code} Error: {raw_err}") from e
        except urllib.error.URLError as e:
            raise SentinelError(f"Network error connecting to {url}: {e.reason}") from e

    def health(self) -> Dict[str, Any]:
        """Check cluster and search health."""
        return self._request("GET", "/api/v1/health")

    def search(
        self,
        query: str,
        top_k: int = 10,
        tenant_id: Optional[str] = None,
    ) -> List[SearchHit]:
        """
        Execute multi-tenant hybrid search combining dense BGE vectors and BM25 sparse fusion.
        """
        payload = {
            "query": query,
            "top_k": top_k,
            "tenant_id": tenant_id or self.tenant_id,
        }
        res = self._request("POST", "/api/v1/search", data=payload, tenant_id=tenant_id)
        hits = []
        for raw in res.get("hits", []):
            hits.append(
                SearchHit(
                    id=raw.get("id", ""),
                    score=float(raw.get("score", 0.0)),
                    text=raw.get("text", ""),
                    span=raw.get("span"),
                )
            )
        return hits


if __name__ == "__main__":
    client = SentinelClient(tenant_id="engineering-team")
    print("Testing Sentinel Python SDK...")
    try:
        health = client.health()
        print(f"Server health: {health}")
    except Exception as e:
        print(f"Client initialized (server offline demo mode): {e}")
