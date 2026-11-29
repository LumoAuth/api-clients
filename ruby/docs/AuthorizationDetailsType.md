# LumoAuthApiClient::AuthorizationDetailsType

## Properties

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **id** | **Integer** |  |  |
| **type** | **String** | The identifier that a request names in authorization_details[].type. Cannot change. |  |
| **name** | **String** | Shown on the consent page. |  |
| **description** | **String** | Shown on the consent page under the name. |  |
| **allowed_fields** | **Array&lt;String&gt;** | The common fields that a request of this type may carry; null &#x3D; all of them. |  |
| **allowed_actions** | **Array&lt;String&gt;** | The values that actions may hold; null &#x3D; any value. |  |
| **created_at** | **Time** |  |  |
| **updated_at** | **Time** |  |  |

## Example

```ruby
require 'lumoauth_api_client'

instance = LumoAuthApiClient::AuthorizationDetailsType.new(
  id: null,
  type: payment_initiation,
  name: Payment,
  description: null,
  allowed_fields: null,
  allowed_actions: null,
  created_at: null,
  updated_at: null
)
```

