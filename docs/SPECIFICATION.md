# Technical Specification: SentinelRetrieve

## 1. System Mathematical Foundations

### 1.1 Dense Embedding Representation
Given a chunk $c \in \mathcal{C}$, the dense embedding vector $\mathbf{v}_d \in \mathbb{R}^{384}$ is computed via FastEmbed's quantized ONNX execution of `bge-small-en-v1.5`:
$$\mathbf{v}_d = \mathrm{Normalize}\left(\mathrm{MeanPooling}\left(\mathrm{Transformer}(c)\right)\right), \quad \|\mathbf{v}_d\|_2 = 1$$

### 1.2 Sparse Lexical Scoring (BM25)
For a query $q$ composed of terms $t \in q$ and document chunk $D$:
$$\mathrm{Score}_{\mathrm{BM25}}(D, q) = \sum_{t \in q} \mathrm{IDF}(t) \cdot \frac{f(t, D) \cdot (k_1 + 1)}{f(t, D) + k_1 \cdot \left(1 - b + b \cdot \frac{|D|}{\mathrm{avgdl}}\right)}$$
where $k_1 = 1.2$ and $b = 0.75$.

### 1.3 Reciprocal Rank Fusion (RRF)
To prevent calibration skew between unbounded BM25 scores and cosine distances $[-1, 1]$, results are combined via rank positions:
$$RRF(d) = \sum_{m \in \{\text{dense}, \text{sparse}\}} \frac{1}{k + \mathrm{rank}_m(d)}$$
where the default smoothing factor $k = 60.0$.

---

## 2. Security & Zero-Trust Invariants

1. **Tenancy Boundary Guarantee**:
   All vector search calls require `TenantId`. Any attempt to construct a `TenantId` with empty strings or non-alphanumeric separators panics at construction in tests, and yields `Err(CoreError::InvalidTenantId)` in production paths. No query reaches the Qdrant filter without a matching tenant payload filter:
   ```json
   { "must": [{ "key": "tenant_id", "match": { "value": "<tenant>" } }] }
   ```
2. **Deterministic Prompt Injection Filtering**:
   Queries are screened through Aho-Corasick multi-pattern search followed by structural regular expressions. Regexes run against normalized UTF-8 lowercased tokens. Sub-millisecond pre-flight checks reject adversarial payload classes before expensive embedding or database IO.
3. **HMAC Cryptographic Audit Log**:
   Every state mutation and query access emits an `AuditEvent` with an SHA-256 HMAC signature computed across `(timestamp, tenant_id, action, target_id)`. The log is tamper-evident.
