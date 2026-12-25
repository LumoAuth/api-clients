# LumoAuthApiClient::AskResponse

## Properties

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **allowed** | **Boolean** |  | [optional] |
| **action** | **String** |  | [optional] |
| **context** | **Object** |  | [optional] |
| **reason** | **String** |  | [optional] |
| **decided_by** | **String** | Which check produced the answer. Always pdp for a user caller. limit: a limit rule of the organization refused a use that the capability check allowed. | [optional] |
| **limit** | **Object** | Only with decided_by limit: the rule (limit_id, rule, reason, action, scope, window, on_exceed, max_count, used_count, max_amount, used_amount, currency, window_ends_at). | [optional] |
| **retry_after** | **Integer** | Only with decided_by limit: seconds until the window ends (also in the Retry-After header); null for a limit per task. | [optional] |
| **needs_approval** | **Boolean** | Only with decided_by limit: the rule sends a use above the ceiling to a person. Ask for an approval. | [optional] |
| **audit_id** | **String** |  | [optional] |
| **action_id** | **String** | Agent callers: the id of the signed action record of this decision. Also sent as the Lumo-Action-Id response header. Send it back as action_id in the tool-call report. | [optional] |

## Example

```ruby
require 'lumoauth_api_client'

instance = LumoAuthApiClient::AskResponse.new(
  allowed: true,
  action: document:read,
  context: null,
  reason: null,
  decided_by: null,
  limit: null,
  retry_after: null,
  needs_approval: null,
  audit_id: null,
  action_id: act_5f2c0e9a7b3d4c1e8f6a2b1c
)
```

