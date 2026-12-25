# LumoAuthApiClient::McpServerRuntimeToolsRequestToolsItem

## Properties

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **definition** | **Object** | The tool as a tools/list result carries it: name, title, description, inputSchema, outputSchema, annotations. |  |
| **hash** | **String** | The hash that the server computed (sha256:…). LumoAuth computes its own. | [optional] |

## Example

```ruby
require 'lumoauth_api_client'

instance = LumoAuthApiClient::McpServerRuntimeToolsRequestToolsItem.new(
  definition: null,
  hash: null
)
```

