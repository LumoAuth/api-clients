# LumoAuthApiClient::McpServerRuntimeToolsRequest

## Properties

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **tools** | [**Array&lt;McpServerRuntimeToolsRequestToolsItem&gt;**](McpServerRuntimeToolsRequestToolsItem.md) |  |  |
| **complete** | **Boolean** | Whether the list is every tool that the server serves. Default true. | [optional] |
| **client** | [**McpServerRuntimeToolsRequestClient**](McpServerRuntimeToolsRequestClient.md) |  | [optional] |

## Example

```ruby
require 'lumoauth_api_client'

instance = LumoAuthApiClient::McpServerRuntimeToolsRequest.new(
  tools: null,
  complete: null,
  client: null
)
```

