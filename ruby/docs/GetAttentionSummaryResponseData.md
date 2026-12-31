# LumoAuthApiClient::GetAttentionSummaryResponseData

## Properties

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **score** | **Integer** |  | [optional] |
| **raise** | [**Array&lt;GetAttentionSummaryResponseDataRaiseItem&gt;**](GetAttentionSummaryResponseDataRaiseItem.md) |  | [optional] |
| **clear_weeks** | **Integer** |  | [optional] |
| **open** | [**GetAttentionSummaryResponseDataOpen**](GetAttentionSummaryResponseDataOpen.md) |  | [optional] |
| **last_checked_at** | **Time** |  | [optional] |
| **checks** | **Array&lt;String&gt;** | What LumoAuth checks for this caller | [optional] |
| **portal_url** | **String** |  | [optional] |
| **generated_at** | **Time** |  | [optional] |

## Example

```ruby
require 'lumoauth_api_client'

instance = LumoAuthApiClient::GetAttentionSummaryResponseData.new(
  score: null,
  raise: null,
  clear_weeks: null,
  open: null,
  last_checked_at: null,
  checks: null,
  portal_url: null,
  generated_at: null
)
```

