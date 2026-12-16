# LumoAuthApiClient::CrossAppAccessPolicy

## Properties

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **id** | **Integer** |  |  |
| **client_id** | **String** | client_id of the requesting client in this organization. |  |
| **target_audience** | **String** | Issuer URL of the target authorization server. |  |
| **target_client_id** | **String** | The client ID that this client has at the target; the client_id of the assertions. |  |
| **allowed_scopes** | **Array&lt;String&gt;** | The most that an assertion may carry; [] &#x3D; no scopes. |  |
| **active** | **Boolean** |  |  |
| **created_at** | **Time** |  |  |

## Example

```ruby
require 'lumoauth_api_client'

instance = LumoAuthApiClient::CrossAppAccessPolicy.new(
  id: null,
  client_id: null,
  target_audience: https://auth.partner.example,
  target_client_id: null,
  allowed_scopes: null,
  active: null,
  created_at: null
)
```

