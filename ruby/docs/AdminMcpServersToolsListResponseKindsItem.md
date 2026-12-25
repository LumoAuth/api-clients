# LumoAuthApiClient::AdminMcpServersToolsListResponseKindsItem

## Properties

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **kind** | **String** |  | [optional] |
| **label** | **String** |  | [optional] |
| **meaning** | **String** |  | [optional] |
| **effects** | **Array&lt;String&gt;** | The rule values that the kind may have. | [optional] |
| **follows_write** | **Boolean** | True for execute, external and admin: the kind uses the rule for write while it has no rule of its own. | [optional] |
| **rule** | **String** | The rule of the kind on this server now. | [optional] |

## Example

```ruby
require 'lumoauth_api_client'

instance = LumoAuthApiClient::AdminMcpServersToolsListResponseKindsItem.new(
  kind: null,
  label: Tools that only read,
  meaning: Reads data. Changes nothing.,
  effects: null,
  follows_write: null,
  rule: null
)
```

