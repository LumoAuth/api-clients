# LumoAuthApiClient::McpServerRuntimeConfigResponseToolPolicy

## Properties

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **enabled** | **Boolean** |  | [optional] |
| **rules** | **Object** | The rule of each of the six kinds: read, write, execute, external, destructive, admin. | [optional] |

## Example

```ruby
require 'lumoauth_api_client'

instance = LumoAuthApiClient::McpServerRuntimeConfigResponseToolPolicy.new(
  enabled: null,
  rules: null
)
```

