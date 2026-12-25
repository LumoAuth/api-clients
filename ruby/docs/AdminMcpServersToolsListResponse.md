# LumoAuthApiClient::AdminMcpServersToolsListResponse

## Properties

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **data** | [**Array&lt;AdminMcpServersToolsListResponseDataItem&gt;**](AdminMcpServersToolsListResponseDataItem.md) |  | [optional] |
| **server_id** | **String** |  | [optional] |
| **pinning_mode** | **String** |  | [optional] |
| **kinds** | [**Array&lt;AdminMcpServersToolsListResponseKindsItem&gt;**](AdminMcpServersToolsListResponseKindsItem.md) | The six kinds in the order of the LumoAuth Guard, with its label and sentence for each, word for word. | [optional] |
| **baseline_at** | **Time** |  | [optional] |
| **hash_form** | **String** |  | [optional] |

## Example

```ruby
require 'lumoauth_api_client'

instance = LumoAuthApiClient::AdminMcpServersToolsListResponse.new(
  data: null,
  server_id: null,
  pinning_mode: null,
  kinds: null,
  baseline_at: null,
  hash_form: lumoauth-tool-hash-1
)
```

