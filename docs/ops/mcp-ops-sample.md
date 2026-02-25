# mcp-ops-sample (read-only)

Example MCP server profile for Ops diagnostics tools.

Suggested tools (5-10):
- `ops-host-info`
- `ops-cpu-mem-disk`
- `ops-process-list`
- `ops-service-status`
- `ops-tail-logs`
- `ops-network-sockets`
- `ops-dns-check`
- `ops-http-check`

All tools should be read-only and must not mutate infrastructure.

Example agent config snippet:

```json
{
  "name": "ops",
  "description": "SHAI Ops agent",
  "tools": {
    "builtin": ["bash", "read", "find", "fetch"],
    "mcp": {
      "ops-sample": {
        "config": {
          "type": "stdio",
          "command": "mcp-ops-sample"
        },
        "enabled_tools": ["*"],
        "required": false
      }
    }
  }
}
```
