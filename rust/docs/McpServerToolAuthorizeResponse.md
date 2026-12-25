# McpServerToolAuthorizeResponse

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**allowed** | Option<**bool**> |  | [optional]
**reason** | Option<**String**> |  | [optional]
**max_age** | Option<**i32**> | Single form, allowed answers: seconds for which the MCP server may reuse this answer. 0 when a limit rule counted the call: ask again for every call. | [optional]
**limit** | Option<[**serde_json::Value**](.md)> | With reason limit_exceeded: the rule that refused the call (limit_id, rule, reason, action, scope, window, …). | [optional]
**retry_after** | Option<**i32**> | With reason limit_exceeded: seconds until the window of the rule ends. | [optional]
**message** | Option<**String**> | With reason limit_exceeded: one sentence for the caller. | [optional]
**needs_approval** | Option<**bool**> | With reason limit_exceeded: the rule sends a call above the ceiling to a person. | [optional]
**tier** | Option<**String**> | The kind of the tool: one of the six kinds of the LumoAuth Guard. | [optional]
**effect** | Option<**String**> |  | [optional]
**subject** | Option<[**serde_json::Value**](.md)> |  | [optional]
**resource** | Option<[**serde_json::Value**](.md)> |  | [optional]
**decisions** | Option<[**serde_json::Value**](.md)> | List form only: tool name to {allowed, reason, tier, effect}. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


