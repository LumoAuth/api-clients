# AdminMcpServersToolsApproveRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**tools** | Option<[**Vec<models::AdminMcpServersToolsApproveRequestToolsItem>**](AdminMcpServersToolsApproveRequestToolsItem.md)> |  | [optional]
**all** | Option<**bool**> | Approve every waiting definition. Needs `waiting_version`. Use `tools` or `all`, not both. | [optional]
**waiting_version** | Option<**String**> | With `all`: the `waiting_version` of the tool list that was reviewed. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


