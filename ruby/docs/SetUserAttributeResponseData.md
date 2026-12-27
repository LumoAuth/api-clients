# LumoAuthApiClient::SetUserAttributeResponseData

## Properties

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **user_id** | **String** |  | [optional] |
| **attribute_slug** | **String** |  | [optional] |
| **value** | **Object** | The stored value (any JSON type) | [optional] |
| **defined** | **Boolean** | Whether a user attribute with this slug is defined. When false, the value is stored as a trait that policies read only as &#x60;user.trait_&lt;slug&gt;&#x60;. | [optional] |

## Example

```ruby
require 'lumoauth_api_client'

instance = LumoAuthApiClient::SetUserAttributeResponseData.new(
  user_id: null,
  attribute_slug: null,
  value: null,
  defined: null
)
```

