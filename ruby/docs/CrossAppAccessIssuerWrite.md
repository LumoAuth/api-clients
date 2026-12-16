# LumoAuthApiClient::CrossAppAccessIssuerWrite

## Properties

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **issuer** | **String** | https issuer URL, as in the iss claim. Unique in the organization. | [optional] |
| **jwks_uri** | **String** | https address of the provider&#39;s public keys, publicly reachable. | [optional] |
| **allowed_client_id** | **String** | client_id of a confidential client of the organization. | [optional] |
| **allowed_redeeming_client_ids** | **Array&lt;String&gt;** |  | [optional] |
| **enabled** | **Boolean** |  | [optional][default to true] |

## Example

```ruby
require 'lumoauth_api_client'

instance = LumoAuthApiClient::CrossAppAccessIssuerWrite.new(
  issuer: https://idp.partner.example,
  jwks_uri: null,
  allowed_client_id: null,
  allowed_redeeming_client_ids: null,
  enabled: null
)
```

