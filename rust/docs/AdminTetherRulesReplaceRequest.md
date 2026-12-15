# AdminTetherRulesReplaceRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**version** | Option<**i32**> | The version the change was made from. When the stored version is another one, nothing is changed and the answer is 409. Without it there is no such check. | [optional]
**fail** | Option<**String**> | What a device does when it cannot read its rules. Not sent: no change. | [optional]
**message** | Option<**String**> | What the coding agent is told when a rule blocks it. Not sent: no change. | [optional]
**list** | [**Vec<models::AdminTetherRulesReplaceRequestListItem>**](AdminTetherRulesReplaceRequestListItem.md) |  | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


