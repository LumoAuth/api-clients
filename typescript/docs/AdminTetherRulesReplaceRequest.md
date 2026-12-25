# AdminTetherRulesReplaceRequest


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**version** | **number** | The version the change was made from. When the stored version is another one, nothing is changed and the answer is 409. Without it there is no such check. | [optional] [default to undefined]
**fail** | **string** | What a device does when it cannot read its rules. Not sent: no change. | [optional] [default to undefined]
**message** | **string** | What the coding agent is told when a rule blocks it. Not sent: no change. | [optional] [default to undefined]
**mode** | **string** | monitor: every rule records what it would have done and blocks nothing. enforce: Deny and Ask rules apply, except the rules that are in monitor mode themselves. A new organization starts with monitor. Not sent: no change. | [optional] [default to undefined]
**monitor_until** | **string** | With mode monitor: the day (UTC) from which the rules enforce by themselves. null: until mode is set to enforce. Not sent: no change, and null when mode is sent as enforce. | [optional] [default to undefined]
**ask_seconds** | **number** | How long an Ask rule waits for a person before the action is blocked. Not sent: no change. | [optional] [default to undefined]
**list** | [**Array&lt;AdminTetherRulesReplaceRequestListItem&gt;**](AdminTetherRulesReplaceRequestListItem.md) |  | [default to undefined]

## Example

```typescript
import { AdminTetherRulesReplaceRequest } from '@lumoauth/api-client';

const instance: AdminTetherRulesReplaceRequest = {
    version,
    fail,
    message,
    mode,
    monitor_until,
    ask_seconds,
    list,
};
```

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)
