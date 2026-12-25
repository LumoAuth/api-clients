# LumoAuthApiClient::AgentsMeToolCallsRequestCallsItem

## Properties

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **tool** | **String** |  |  |
| **server_id** | **String** | The MCP server the tool belongs to, when it has one. | [optional] |
| **decision** | **String** |  |  |
| **outcome** | **String** | not_run for a call that was denied, refused, expired or blocked (the default for those). | [optional] |
| **duration_ms** | **Integer** |  | [optional] |
| **arguments_sha256** | **String** | SHA-256 of the arguments as the host serialized them. The arguments themselves are never sent. | [optional] |
| **audit_id** | **String** | audit_id of the Ask API answer that allowed or denied the call. | [optional] |
| **occurred_at** | **Time** | When the call ran; within the last 24 hours. | [optional] |
| **error_code** | **String** | A short code for a failed call, never a message. | [optional] |
| **action_id** | **String** | The action_id of the LumoAuth decision that this call followed (Ask API answer, or the Lumo-Action-Id response header). Joins the report to that decision in the action record. It must be a decision recorded for this agent. | [optional] |
| **task_id** | **String** | The task that the call belongs to. | [optional] |
| **traceparent** | **String** | W3C trace context of this call, for a report that is sent later or in a batch. Without it the traceparent header of the report request is used. | [optional] |

## Example

```ruby
require 'lumoauth_api_client'

instance = LumoAuthApiClient::AgentsMeToolCallsRequestCallsItem.new(
  tool: gmail.send,
  server_id: mcp_0123456789abcdef01234567,
  decision: null,
  outcome: null,
  duration_ms: null,
  arguments_sha256: null,
  audit_id: null,
  occurred_at: null,
  error_code: null,
  action_id: null,
  task_id: null,
  traceparent: 00-4bf92f3577b34da6a3ce929d0e0e4736-00f067aa0ba902b7-01
)
```

