# LumoAuthApiClient::AdminMcpServersUserGrantsListResponseDataItem

## Properties

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **user_id** | **String** |  | [optional] |
| **all_tools** | **Boolean** | The user may call every tool of the server. | [optional] |
| **tools** | **Array&lt;String&gt;** | Tools granted one by one. | [optional] |

## Example

```ruby
require 'lumoauth_api_client'

instance = LumoAuthApiClient::AdminMcpServersUserGrantsListResponseDataItem.new(
  user_id: null,
  all_tools: null,
  tools: null
)
```

