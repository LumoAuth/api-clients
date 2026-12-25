# AgentsMeToolCallsRequestCallsItem

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**tool** | **String** |  | 
**server_id** | Option<**String**> | The MCP server the tool belongs to, when it has one. | [optional]
**decision** | **String** |  | 
**outcome** | Option<**String**> | not_run for a call that was denied, refused, expired or blocked (the default for those). | [optional]
**duration_ms** | Option<**i32**> |  | [optional]
**arguments_sha256** | Option<**String**> | SHA-256 of the arguments as the host serialized them. The arguments themselves are never sent. | [optional]
**audit_id** | Option<**String**> | audit_id of the Ask API answer that allowed or denied the call. | [optional]
**occurred_at** | Option<**String**> | When the call ran; within the last 24 hours. | [optional]
**error_code** | Option<**String**> | A short code for a failed call, never a message. | [optional]
**action_id** | Option<**String**> | The action_id of the LumoAuth decision that this call followed (Ask API answer, or the Lumo-Action-Id response header). Joins the report to that decision in the action record. It must be a decision recorded for this agent. | [optional]
**task_id** | Option<**String**> | The task that the call belongs to. | [optional]
**traceparent** | Option<**String**> | W3C trace context of this call, for a report that is sent later or in a batch. Without it the traceparent header of the report request is used. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


