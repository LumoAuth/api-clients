# LumoAuthApiClient::SetResourceAttributeRequest

## Properties

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **value** | **Object** | A value of the attribute&#39;s data type. Null clears the stored value; the default of the definition then applies. |  |

## Example

```ruby
require 'lumoauth_api_client'

instance = LumoAuthApiClient::SetResourceAttributeRequest.new(
  value: null
)
```

