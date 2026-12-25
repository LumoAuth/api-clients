# LumoAuthApiClient::McpServerRuntimeTokenStatusResponse

## Properties

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **active** | **Boolean** |  | [optional] |
| **exp** | **Integer** | Expiry of the token (Unix time), when active. | [optional] |
| **reason** | **String** | Why the token is not active. | [optional] |

## Example

```ruby
require 'lumoauth_api_client'

instance = LumoAuthApiClient::McpServerRuntimeTokenStatusResponse.new(
  active: null,
  exp: null,
  reason: null
)
```

