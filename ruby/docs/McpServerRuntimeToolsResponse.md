# LumoAuthApiClient::McpServerRuntimeToolsResponse

## Properties

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **mode** | **String** |  | [optional] |
| **baseline_created** | **Boolean** |  | [optional] |
| **tools** | [**Array&lt;McpServerRuntimeToolsResponseToolsItem&gt;**](McpServerRuntimeToolsResponseToolsItem.md) |  | [optional] |
| **rejected** | **Array&lt;Object&gt;** |  | [optional] |
| **review_url** | **String** |  | [optional] |

## Example

```ruby
require 'lumoauth_api_client'

instance = LumoAuthApiClient::McpServerRuntimeToolsResponse.new(
  mode: null,
  baseline_created: null,
  tools: null,
  rejected: null,
  review_url: null
)
```

