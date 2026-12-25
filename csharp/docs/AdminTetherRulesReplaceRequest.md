# LumoAuth.ApiClient.Model.AdminTetherRulesReplaceRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**VarVersion** | **int** | The version the change was made from. When the stored version is another one, nothing is changed and the answer is 409. Without it there is no such check. | [optional] 
**Fail** | **string** | What a device does when it cannot read its rules. Not sent: no change. | [optional] 
**Message** | **string** | What the coding agent is told when a rule blocks it. Not sent: no change. | [optional] 
**Mode** | **string** | monitor: every rule records what it would have done and blocks nothing. enforce: Deny and Ask rules apply, except the rules that are in monitor mode themselves. A new organization starts with monitor. Not sent: no change. | [optional] 
**MonitorUntil** | **DateOnly?** | With mode monitor: the day (UTC) from which the rules enforce by themselves. null: until mode is set to enforce. Not sent: no change, and null when mode is sent as enforce. | [optional] 
**AskSeconds** | **int** | How long an Ask rule waits for a person before the action is blocked. Not sent: no change. | [optional] 
**List** | [**List&lt;AdminTetherRulesReplaceRequestListItem&gt;**](AdminTetherRulesReplaceRequestListItem.md) |  | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)

