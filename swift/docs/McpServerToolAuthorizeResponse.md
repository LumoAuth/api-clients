# McpServerToolAuthorizeResponse

## Properties
Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**allowed** | **Bool** |  | [optional] 
**reason** | **String** |  | [optional] 
**maxAge** | **Int** | Single form, allowed answers: seconds for which the MCP server may reuse this answer. 0 when a limit rule counted the call: ask again for every call. | [optional] 
**limit** | **AnyCodable** | With reason limit_exceeded: the rule that refused the call (limit_id, rule, reason, action, scope, window, …). | [optional] 
**retryAfter** | **Int** | With reason limit_exceeded: seconds until the window of the rule ends. | [optional] 
**message** | **String** | With reason limit_exceeded: one sentence for the caller. | [optional] 
**needsApproval** | **Bool** | With reason limit_exceeded: the rule sends a call above the ceiling to a person. | [optional] 
**tier** | **String** | The kind of the tool: one of the six kinds of the LumoAuth Guard. | [optional] 
**effect** | **String** |  | [optional] 
**subject** | **AnyCodable** |  | [optional] 
**resource** | **AnyCodable** |  | [optional] 
**decisions** | **AnyCodable** | List form only: tool name to {allowed, reason, tier, effect}. | [optional] 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


