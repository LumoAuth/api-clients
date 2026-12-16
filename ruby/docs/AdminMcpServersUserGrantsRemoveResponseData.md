# LumoAuthApiClient::AdminMcpServersUserGrantsRemoveResponseData

## Properties

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **user_id** | **String** |  | [optional] |
| **server_id** | **String** |  | [optional] |
| **all_tools** | **Boolean** |  | [optional] |
| **tools** | **Array&lt;String&gt;** |  | [optional] |
| **added** | **Array&lt;String&gt;** |  | [optional] |
| **removed** | **Array&lt;String&gt;** |  | [optional] |

## Example

```ruby
require 'lumoauth_api_client'

instance = LumoAuthApiClient::AdminMcpServersUserGrantsRemoveResponseData.new(
  user_id: null,
  server_id: null,
  all_tools: false,
  tools: [],
  added: null,
  removed: null
)
```

