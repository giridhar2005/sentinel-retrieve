/**
 * SentinelRetrieve TypeScript / Node.js SDK
 * Enterprise typed client for secure multi-tenant retrieval.
 */

export interface SearchHit {
  id: string;
  score: number;
  text: string;
  span?: string;
}

export interface SearchOptions {
  query: string;
  topK?: number;
  tenantId?: string;
}

export interface HealthResponse {
  status: string;
  version?: string;
}

export class SentinelError extends Error {
  constructor(message: string, public status?: number) {
    super(message);
    this.name = "SentinelError";
  }
}

export class SecurityViolationError extends SentinelError {
  constructor(message: string) {
    super(message, 403);
    this.name = "SecurityViolationError";
  }
}

export class SentinelClient {
  private baseUrl: string;
  private defaultTenant: string;
  private timeoutMs: number;

  constructor(options?: {
    baseUrl?: string;
    tenantId?: string;
    timeoutMs?: number;
  }) {
    this.baseUrl = (options?.baseUrl || "http://localhost:8080").replace(/\/$/, "");
    this.defaultTenant = options?.tenantId || "default-tenant";
    this.timeoutMs = options?.timeoutMs || 10000;
  }

  private async request<T>(
    path: string,
    method: string,
    body?: Record<string, unknown>,
    tenantId?: string
  ): Promise<T> {
    const url = `${this.baseUrl}${path}`;
    const controller = new AbortController();
    const timer = setTimeout(() => controller.abort(), this.timeoutMs);

    try {
      const response = await fetch(url, {
        method,
        headers: {
          "Content-Type": "application/json",
          "X-Tenant-ID": tenantId || this.defaultTenant,
          "User-Agent": "sentinel-ts-sdk/0.1.0",
        },
        body: body ? JSON.stringify(body) : undefined,
        signal: controller.signal,
      });

      if (!response.ok) {
        const errText = await response.text();
        if (response.status === 403) {
          throw new SecurityViolationError(`Security policy violation: ${errText}`);
        }
        throw new SentinelError(`HTTP ${response.status}: ${errText}`, response.status);
      }

      return (await response.json()) as T;
    } catch (err: any) {
      if (err.name === "AbortError") {
        throw new SentinelError(`Request timeout after ${this.timeoutMs}ms`);
      }
      throw err;
    } finally {
      clearTimeout(timer);
    }
  }

  /** Check server health */
  public async health(): Promise<HealthResponse> {
    return this.request<HealthResponse>("/api/v1/health", "GET");
  }

  /** Execute multi-tenant hybrid search */
  public async search(options: SearchOptions): Promise<SearchHit[]> {
    const data = await this.request<{ hits: SearchHit[] }>(
      "/api/v1/search",
      "POST",
      {
        query: options.query,
        top_k: options.topK ?? 10,
        tenant_id: options.tenantId || this.defaultTenant,
      },
      options.tenantId
    );
    return data.hits || [];
  }
}
