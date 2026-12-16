# LumoAuthApiClient::CrossAppAccessClientWrite

## Properties

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **cross_app_access_enabled** | **Boolean** |  | [optional] |
| **id_jag_redemption_enabled** | **Boolean** | Confidential clients only. | [optional] |

## Example

```ruby
require 'lumoauth_api_client'

instance = LumoAuthApiClient::CrossAppAccessClientWrite.new(
  cross_app_access_enabled: null,
  id_jag_redemption_enabled: null
)
```

