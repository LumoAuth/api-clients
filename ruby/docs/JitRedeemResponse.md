# LumoAuthApiClient::JitRedeemResponse

## Properties

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **redeemed** | **Boolean** |  | [optional] |
| **grant_id** | **String** |  | [optional] |
| **agent_id** | **String** |  | [optional] |
| **task_id** | **String** |  | [optional] |
| **authorization_details** | **Object** | What was approved. | [optional] |
| **call_sha256** | **String** |  | [optional] |
| **amount** | **String** |  | [optional] |
| **currency** | **String** |  | [optional] |
| **use** | **Integer** | Number of this use, counted from 1. | [optional] |
| **max_uses** | **Integer** | Absent for a grant without a use count. | [optional] |
| **uses_remaining** | **Integer** | Absent for a grant without a use count. | [optional] |
| **expires_at** | **Time** |  | [optional] |

## Example

```ruby
require 'lumoauth_api_client'

instance = LumoAuthApiClient::JitRedeemResponse.new(
  redeemed: true,
  grant_id: null,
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

