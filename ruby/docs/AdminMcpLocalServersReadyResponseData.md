# LumoAuthApiClient::AdminMcpLocalServersReadyResponseData

## Properties

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **server_id** | **String** |  | [optional] |
| **name** | **String** |  | [optional] |
| **resource_uri** | **String** |  | [optional] |
| **created** | **Boolean** | false when the address was registered already | [optional] |

## Example

```ruby
require 'lumoauth_api_client'

instance = LumoAuthApiClient::AdminMcpLocalServersReadyResponseData.new(
  server_id: null,
  name: null,
  resource_uri: null,
  created: null
)
```

