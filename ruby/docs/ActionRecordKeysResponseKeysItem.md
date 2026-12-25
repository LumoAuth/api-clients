# LumoAuthApiClient::ActionRecordKeysResponseKeysItem

## Properties

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **kty** | **String** |  |  |
| **kid** | **String** |  |  |
| **use** | **String** |  | [optional] |
| **alg** | **String** |  |  |
| **lumo_key_status** | **String** | active: signs now. rotated: replaced, still trusted for the records it signed. revoked: an administrator revoked it; treat its records with care. removed: the signing key was deleted. | [optional] |

## Example

```ruby
require 'lumoauth_api_client'

instance = LumoAuthApiClient::ActionRecordKeysResponseKeysItem.new(
  kty: null,
  kid: null,
  use: sig,
  alg: RS256,
  lumo_key_status: null
)
```

