# LumoAuth.ApiClient.Model.AdminTetherRulesReplaceRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**VarVersion** | **int** | The version the change was made from. When the stored version is another one, nothing is changed and the answer is 409. Without it there is no such check. | [optional] 
**Fail** | **string** | What a device does when it cannot read its rules. Not sent: no change. | [optional] 
**Message** | **string** | What the coding agent is told when a rule blocks it. Not sent: no change. | [optional] 
**List** | [**List&lt;AdminTetherRulesReplaceRequestListItem&gt;**](AdminTetherRulesReplaceRequestListItem.md) |  | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)

