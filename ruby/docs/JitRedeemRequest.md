# LumoAuthApiClient::JitRedeemRequest

## Properties

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **grant_id** | **String** | Only when the caller authenticates with the agent credential: the &#x60;grant_id&#x60; of the token response (the token&#39;s &#x60;jti&#x60;). Leave it out when the Authorization header carries the just-in-time token itself. | [optional] |
| **call_sha256** | **String** | Digest of the exact call that is about to run: lower-case hex SHA-256 of the RFC 8785 canonical JSON of {\&quot;arguments\&quot;: &lt;arguments object&gt;, \&quot;name\&quot;: &lt;tool or action name&gt;}. Required when the grant is bound to a call. | [optional] |
| **amount** | **String** | Amount of the call that is about to run, as a decimal string. Required when the grant carries an amount and is not bound to a call. | [optional] |
| **currency** | **String** | ISO 4217 code of &#x60;amount&#x60;. | [optional] |

## Example

```ruby
require 'lumoauth_api_client'

instance = LumoAuthApiClient::JitRedeemRequest.new(
  grant_id: null,
  call_sha256: null,
  amount: 50.00,
  currency: USD
)
```

