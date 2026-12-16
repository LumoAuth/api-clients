# LumoAuthApiClient::CrossAppAccessPolicyWrite

## Properties

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **client_id** | **String** | client_id of one of the organization&#39;s clients. | [optional] |
| **target_audience** | **String** | https issuer URL. One policy per client and target. | [optional] |
| **target_client_id** | **String** | Required for an active policy, except for a client that is identified by a client ID metadata document. | [optional] |
| **allowed_scopes** | **Array&lt;String&gt;** |  | [optional] |
| **active** | **Boolean** |  | [optional][default to true] |

## Example

```ruby
require 'lumoauth_api_client'

instance = LumoAuthApiClient::CrossAppAccessPolicyWrite.new(
  client_id: null,
  target_audience: https://auth.partner.example,
  target_client_id: null,
  allowed_scopes: [&quot;calendar.read&quot;],
  active: null
)
```

