# LumoAuthApiClient::AgentApprovalRedeemRequest

## Properties

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **call_sha256** | **String** | Digest of the exact call that is about to run: lower-case hex SHA-256 of the RFC 8785 canonical JSON of {\&quot;arguments\&quot;: &lt;arguments object&gt;, \&quot;name\&quot;: &lt;tool or action name&gt;}. Required when the approval is bound to a call. | [optional] |
| **amount** | **String** | Amount of the call that is about to run. Required when the approval carries an amount and is not bound to a call. | [optional] |
| **currency** | **String** |  | [optional] |

## Example

```ruby
require 'lumoauth_api_client'

instance = LumoAuthApiClient::AgentApprovalRedeemRequest.new(
  call_sha256: null,
  amount: 50.00,
  currency: USD
)
```

