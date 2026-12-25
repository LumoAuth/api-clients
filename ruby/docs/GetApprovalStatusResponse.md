# LumoAuthApiClient::GetApprovalStatusResponse

## Properties

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **approval_token** | **String** |  | [optional] |
| **status** | **String** |  | [optional] |
| **task_id** | **String** |  | [optional] |
| **impact** | **String** |  | [optional] |
| **reason** | **String** |  | [optional] |
| **responded_at** | **Time** |  | [optional] |
| **approved_by** | [**GetApprovalStatusResponseApprovedBy**](GetApprovalStatusResponseApprovedBy.md) |  | [optional] |
| **max_uses** | **Integer** | How often the approval may be redeemed. | [optional] |
| **uses_remaining** | **Integer** |  | [optional] |
| **redeemable_until** | **Time** | Set once approved: until when the approval can be redeemed. | [optional] |

## Example

```ruby
require 'lumoauth_api_client'

instance = LumoAuthApiClient::GetApprovalStatusResponse.new(
  approval_token: null,
  status: approved,
  task_id: null,
  impact: null,
  reason: null,
  responded_at: null,
  approved_by: null,
  max_uses: null,
  uses_remaining: null,
  redeemable_until: null
)
```

