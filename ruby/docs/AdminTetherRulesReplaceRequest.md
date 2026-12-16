# LumoAuthApiClient::AdminTetherRulesReplaceRequest

## Properties

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **version** | **Integer** | The version the change was made from. When the stored version is another one, nothing is changed and the answer is 409. Without it there is no such check. | [optional] |
| **fail** | **String** | What a device does when it cannot read its rules. Not sent: no change. | [optional] |
| **message** | **String** | What the coding agent is told when a rule blocks it. Not sent: no change. | [optional] |
| **list** | [**Array&lt;AdminTetherRulesReplaceRequestListItem&gt;**](AdminTetherRulesReplaceRequestListItem.md) |  |  |

## Example

```ruby
require 'lumoauth_api_client'

instance = LumoAuthApiClient::AdminTetherRulesReplaceRequest.new(
  version: null,
  fail: null,
  message: null,
  list: null
)
```

