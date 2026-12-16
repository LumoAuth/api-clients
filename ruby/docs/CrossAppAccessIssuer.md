# LumoAuthApiClient::CrossAppAccessIssuer

## Properties

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **id** | **Integer** |  |  |
| **issuer** | **String** |  |  |
| **jwks_uri** | **String** | null &#x3D; found through the issuer&#39;s metadata. |  |
| **allowed_client_id** | **String** | Only assertions that name this client_id are accepted. |  |
| **allowed_redeeming_client_ids** | **Array&lt;String&gt;** | The clients that may redeem; [] &#x3D; every client with redemption on. |  |
| **subject_mapping_strategy** | **String** | How the person of an assertion is found: email &#x3D; by verified email address. | [readonly] |
| **enabled** | **Boolean** |  |  |
| **created_at** | **Time** |  |  |

## Example

```ruby
require 'lumoauth_api_client'

instance = LumoAuthApiClient::CrossAppAccessIssuer.new(
  id: null,
  issuer: https://idp.partner.example,
  jwks_uri: null,
  allowed_client_id: null,
  allowed_redeeming_client_ids: null,
  subject_mapping_strategy: null,
  enabled: null,
  created_at: null
)
```

