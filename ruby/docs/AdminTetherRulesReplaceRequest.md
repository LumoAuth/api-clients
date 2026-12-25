# LumoAuthApiClient::AdminTetherRulesReplaceRequest

## Properties

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **version** | **Integer** | The version the change was made from. When the stored version is another one, nothing is changed and the answer is 409. Without it there is no such check. | [optional] |
| **fail** | **String** | What a device does when it cannot read its rules. Not sent: no change. | [optional] |
| **message** | **String** | What the coding agent is told when a rule blocks it. Not sent: no change. | [optional] |
| **mode** | **String** | monitor: every rule records what it would have done and blocks nothing. enforce: Deny and Ask rules apply, except the rules that are in monitor mode themselves. A new organization starts with monitor. Not sent: no change. | [optional] |
| **monitor_until** | **Date** | With mode monitor: the day (UTC) from which the rules enforce by themselves. null: until mode is set to enforce. Not sent: no change, and null when mode is sent as enforce. | [optional] |
| **ask_seconds** | **Integer** | How long an Ask rule waits for a person before the action is blocked. Not sent: no change. | [optional] |
| **list** | [**Array&lt;AdminTetherRulesReplaceRequestListItem&gt;**](AdminTetherRulesReplaceRequestListItem.md) |  |  |

## Example

```ruby
require 'lumoauth_api_client'

instance = LumoAuthApiClient::AdminTetherRulesReplaceRequest.new(
  version: null,
  fail: null,
  message: null,
  mode: null,
  monitor_until: null,
  ask_seconds: null,
  list: null
)
```

