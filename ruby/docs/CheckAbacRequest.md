# LumoAuthApiClient::CheckAbacRequest

## Properties

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **resource_type** | **String** |  |  |
| **action** | **String** |  |  |
| **resource_id** | **String** |  | [optional] |
| **user_id** | **String** | Ask about this user instead of the caller. Needs the &#x60;authz:check&#x60; scope (or the &#x60;authz.check&#x60; permission). Required with an API key. | [optional] |
| **environment** | **Hash&lt;String, Object&gt;** | Values of defined environment attributes. | [optional] |

## Example

```ruby
require 'lumoauth_api_client'

instance = LumoAuthApiClient::CheckAbacRequest.new(
  resource_type: null,
  action: null,
  resource_id: null,
  user_id: null,
  environment: null
)
```

