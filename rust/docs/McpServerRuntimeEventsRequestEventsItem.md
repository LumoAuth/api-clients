# McpServerRuntimeEventsRequestEventsItem

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**r#type** | **String** |  | 
**reason** | Option<**String**> | `request_refused` only. | [optional]
**tool** | Option<**String**> |  | [optional]
**count** | Option<**i32**> | `request_refused` only. | [optional]
**action_id** | Option<**String**> | `tool_outcome` only: the `Lumo-Action-Id` of the decision that allowed the call. | [optional]
**outcome** | Option<**String**> | `tool_outcome` only. | [optional]
**duration_ms** | Option<**i32**> | `tool_outcome` only: how long the tool ran. | [optional]
**error_code** | Option<**String**> | `tool_outcome` only: a short code (1 to 64 letters, digits, \"_\", \".\", \":\" or \"-\"), never a message. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


