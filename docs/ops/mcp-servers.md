# Adding Ops MCP servers

1. Install or expose your MCP server (`stdio`, `http`, or `sse`).
2. Add it in your agent config under `tools.mcp`.
3. Start with `enabled_tools` allowlist and keep `required: false` during rollout.
4. Validate that tools are read-only before enabling in production.

Example (HTTP):

```json
{
  "tools": {
    "mcp": {
      "ops-k8s": {
        "config": {
          "type": "http",
          "url": "https://example.internal/mcp"
        },
        "enabled_tools": ["kubectl-get", "kubectl-describe", "kubectl-logs"],
        "required": false
      }
    }
  }
}
```
