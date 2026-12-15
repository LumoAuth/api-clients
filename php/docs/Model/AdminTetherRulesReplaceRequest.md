# # AdminTetherRulesReplaceRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**version** | **int** | The version the change was made from. When the stored version is another one, nothing is changed and the answer is 409. Without it there is no such check. | [optional]
**fail** | **string** | What a device does when it cannot read its rules. Not sent: no change. | [optional]
**message** | **string** | What the coding agent is told when a rule blocks it. Not sent: no change. | [optional]
**list** | [**\LumoAuth\ApiClient\Model\AdminTetherRulesReplaceRequestListItem[]**](AdminTetherRulesReplaceRequestListItem.md) |  |

[[Back to Model list]](../../README.md#models) [[Back to API list]](../../README.md#endpoints) [[Back to README]](../../README.md)
