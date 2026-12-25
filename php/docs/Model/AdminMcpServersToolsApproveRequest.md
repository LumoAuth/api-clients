# # AdminMcpServersToolsApproveRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**tools** | [**\LumoAuth\ApiClient\Model\AdminMcpServersToolsApproveRequestToolsItem[]**](AdminMcpServersToolsApproveRequestToolsItem.md) |  | [optional]
**all** | **bool** | Approve every waiting definition. Needs &#x60;waiting_version&#x60;. Use &#x60;tools&#x60; or &#x60;all&#x60;, not both. | [optional]
**waitingVersion** | **string** | With &#x60;all&#x60;: the &#x60;waiting_version&#x60; of the tool list that was reviewed. | [optional]

[[Back to Model list]](../../README.md#models) [[Back to API list]](../../README.md#endpoints) [[Back to README]](../../README.md)
