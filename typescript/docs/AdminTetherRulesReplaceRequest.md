# AdminTetherRulesReplaceRequest


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**version** | **number** | The version the change was made from. When the stored version is another one, nothing is changed and the answer is 409. Without it there is no such check. | [optional] [default to undefined]
**fail** | **string** | What a device does when it cannot read its rules. Not sent: no change. | [optional] [default to undefined]
**message** | **string** | What the coding agent is told when a rule blocks it. Not sent: no change. | [optional] [default to undefined]
**list** | [**Array&lt;AdminTetherRulesReplaceRequestListItem&gt;**](AdminTetherRulesReplaceRequestListItem.md) |  | [default to undefined]

## Example

```typescript
import { AdminTetherRulesReplaceRequest } from '@lumoauth/api-client';

const instance: AdminTetherRulesReplaceRequest = {
    version,
    fail,
    message,
    list,
};
```

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)
