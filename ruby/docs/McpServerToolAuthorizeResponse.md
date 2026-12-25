# LumoAuthApiClient::McpServerToolAuthorizeResponse

## Properties

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **allowed** | **Boolean** |  | [optional] |
| **reason** | **String** |  | [optional] |
| **max_age** | **Integer** | Single form, allowed answers: seconds for which the MCP server may reuse this answer. 0 when a limit rule counted the call: ask again for every call. | [optional] |
| **limit** | **Object** | With reason limit_exceeded: the rule that refused the call (limit_id, rule, reason, action, scope, window, …). | [optional] |
| **retry_after** | **Integer** | With reason limit_exceeded: seconds until the window of the rule ends. | [optional] |
| **message** | **String** | With reason limit_exceeded: one sentence for the caller. | [optional] |
| **needs_approval** | **Boolean** | With reason limit_exceeded: the rule sends a call above the ceiling to a person. | [optional] |
| **tier** | **String** | The kind of the tool: one of the six kinds of the LumoAuth Guard. | [optional] |
| **effect** | **String** |  | [optional] |
| **subject** | **Object** |  | [optional] |
| **resource** | **Object** |  | [optional] |
| **decisions** | **Object** | List form only: tool name to {allowed, reason, tier, effect}. | [optional] |

## Example

```ruby
require 'lumoauth_api_client'

instance = LumoAuthApiClient::McpServerToolAuthorizeResponse.new(
  allowed: true,
  reason: null,
  max_age: null,
  limit: null,
  retry_after: null,
  message: null,
  needs_approval: null,
  tier: null,
  effect: null,
  subject: null,
  resource: null,
  decisions: null
)
```

