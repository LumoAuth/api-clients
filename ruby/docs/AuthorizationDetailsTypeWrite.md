# LumoAuthApiClient::AuthorizationDetailsTypeWrite

## Properties

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **type** | **String** | 1 to 128 characters of a name or URI: letters, digits and URI characters, starting with a letter or digit, no spaces. Unique in the organization. | [optional] |
| **name** | **String** |  | [optional] |
| **description** | **String** |  | [optional] |
| **allowed_fields** | **Array&lt;String&gt;** | null (the default) &#x3D; every common field. | [optional] |
| **allowed_actions** | **Array&lt;String&gt;** | null (the default) &#x3D; any action. | [optional] |

## Example

```ruby
require 'lumoauth_api_client'

instance = LumoAuthApiClient::AuthorizationDetailsTypeWrite.new(
  type: payment_initiation,
  name: Payment,
  description: null,
  allowed_fields: null,
  allowed_actions: null
)
```

