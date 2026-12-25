# LumoAuth.ApiClient.Model.McpServerToolAuthorizeResponse

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**Allowed** | **bool** |  | [optional] 
**Reason** | **string** |  | [optional] 
**MaxAge** | **int** | Single form, allowed answers: seconds for which the MCP server may reuse this answer. 0 when a limit rule counted the call: ask again for every call. | [optional] 
**Limit** | **Object** | With reason limit_exceeded: the rule that refused the call (limit_id, rule, reason, action, scope, window, …). | [optional] 
**RetryAfter** | **int?** | With reason limit_exceeded: seconds until the window of the rule ends. | [optional] 
**Message** | **string** | With reason limit_exceeded: one sentence for the caller. | [optional] 
**NeedsApproval** | **bool** | With reason limit_exceeded: the rule sends a call above the ceiling to a person. | [optional] 
**Tier** | **string** | The kind of the tool: one of the six kinds of the LumoAuth Guard. | [optional] 
**Effect** | **string** |  | [optional] 
**Subject** | **Object** |  | [optional] 
**Resource** | **Object** |  | [optional] 
**Decisions** | **Object** | List form only: tool name to {allowed, reason, tier, effect}. | [optional] 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)

