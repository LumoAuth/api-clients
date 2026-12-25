# LumoAuthApiClient::AgentApprovalRedeemResponse

## Properties

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **redeemed** | **Boolean** |  | [optional] |
| **agent_id** | **String** |  | [optional] |
| **task_id** | **String** |  | [optional] |
| **authorization_details** | **Object** | What was approved; absent for a request without a structured action. | [optional] |
| **call_sha256** | **String** |  | [optional] |
| **amount** | **String** |  | [optional] |
| **currency** | **String** |  | [optional] |
| **use** | **Integer** |  | [optional] |
| **max_uses** | **Integer** |  | [optional] |
| **uses_remaining** | **Integer** |  | [optional] |
| **expires_at** | **Time** | Until when the remaining uses can be redeemed. | [optional] |

## Example

```ruby
require 'lumoauth_api_client'

instance = LumoAuthApiClient::AgentApprovalRedeemResponse.new(
  redeemed: true,
  agent_id: null,
  task_id: null,
  authorization_details: null,
  call_sha256: null,
  amount: null,
  currency: null,
  use: null,
  max_uses: null,
  uses_remaining: null,
  expires_at: null
)
```

