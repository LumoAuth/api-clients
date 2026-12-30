# LumoAuthApiClient::AdminMcpLocalServersReadyResponse

## Properties

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **data** | [**AdminMcpLocalServersReadyResponseData**](AdminMcpLocalServersReadyResponseData.md) |  | [optional] |
| **server_key** | **String** | lmsk_…: shown once. Set it as LUMOAUTH_MCP_SERVER_KEY. | [optional] |

## Example

```ruby
require 'lumoauth_api_client'

instance = LumoAuthApiClient::AdminMcpLocalServersReadyResponse.new(
  data: null,
  server_key: null
)
```

