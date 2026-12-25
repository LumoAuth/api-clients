# LumoAuthApiClient::McpServerRuntimeConfigResponseChecks

## Properties

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **strict_ttl** | **Integer** |  | [optional] |
| **relaxed_ttl** | **Integer** |  | [optional] |
| **refresh_interval** | **Integer** |  | [optional] |

## Example

```ruby
require 'lumoauth_api_client'

instance = LumoAuthApiClient::McpServerRuntimeConfigResponseChecks.new(
  strict_ttl: 5,
  relaxed_ttl: 60,
  refresh_interval: 60
)
```

