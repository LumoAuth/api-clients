# LumoAuthApiClient::CrossAppAccessClient

## Properties

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **id** | **Integer** |  |  |
| **client_id** | **String** |  |  |
| **name** | **String** |  |  |
| **cross_app_access_enabled** | **Boolean** | The client may obtain identity assertions (it also needs a grant policy). |  |
| **id_jag_redemption_enabled** | **Boolean** | The client may redeem identity assertions of trusted issuers. |  |

## Example

```ruby
require 'lumoauth_api_client'

instance = LumoAuthApiClient::CrossAppAccessClient.new(
  id: null,
  client_id: null,
  name: null,
  cross_app_access_enabled: null,
  id_jag_redemption_enabled: null
)
```

