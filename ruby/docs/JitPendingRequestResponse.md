# LumoAuthApiClient::JitPendingRequestResponse

## Properties

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **request_id** | **String** |  | [optional] |
| **agent_id** | **String** |  | [optional] |
| **agent_name** | **String** |  | [optional] |
| **agent** | **Object** |  | [optional] |
| **task_id** | **String** |  | [optional] |
| **authorization_details** | **Object** |  | [optional] |
| **justification** | **String** |  | [optional] |
| **risk_level** | **String** |  | [optional] |
| **on_behalf_of** | **String** |  | [optional] |
| **delegation_consent_required** | **Boolean** |  | [optional] |
| **your_consent_required** | **Boolean** |  | [optional] |
| **can_decide** | **Boolean** | Whether an approve or deny by the caller would be accepted now. | [optional] |
| **reason** | **String** | Why the caller cannot decide the request; null when &#x60;can_decide&#x60; is true. | [optional] |
| **reason_description** | **String** |  | [optional] |
| **requested_ttl** | **Integer** |  | [optional] |
| **created_at** | **Time** |  | [optional] |
| **expires_at** | **Time** |  | [optional] |

## Example

```ruby
require 'lumoauth_api_client'

instance = LumoAuthApiClient::JitPendingRequestResponse.new(
  request_id: null,
  agent_id: null,
  agent_name: null,
  agent: null,
  task_id: null,
  authorization_details: null,
  justification: null,
  risk_level: null,
  on_behalf_of: null,
  delegation_consent_required: null,
  your_consent_required: null,
  can_decide: null,
  reason: null,
  reason_description: null,
  requested_ttl: null,
  created_at: null,
  expires_at: null
)
```

