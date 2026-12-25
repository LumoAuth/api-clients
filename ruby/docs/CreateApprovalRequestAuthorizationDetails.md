# LumoAuthApiClient::CreateApprovalRequestAuthorizationDetails

## Properties

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **type** | **String** | Required. The resource that the action is on. | [optional] |
| **actions** | **Array&lt;String&gt;** |  | [optional] |
| **identifier** | **String** |  | [optional] |
| **amount** | **String** | Decimal string, greater than zero, no more decimal places than the currency has. A JSON number is refused. | [optional] |
| **currency** | **String** | ISO 4217 code in upper case. Required with amount. | [optional] |
| **max_uses** | **Integer** | How often the approval may be redeemed. | [optional][default to 1] |
| **call_sha256** | **String** | Digest of the exact call. The approval is then redeemable for that call only. | [optional] |

## Example

```ruby
require 'lumoauth_api_client'

instance = LumoAuthApiClient::CreateApprovalRequestAuthorizationDetails.new(
  type: refunds,
  actions: [&quot;create&quot;],
  identifier: order_8841,
  amount: 50.00,
  currency: USD,
  max_uses: null,
  call_sha256: null
)
```

