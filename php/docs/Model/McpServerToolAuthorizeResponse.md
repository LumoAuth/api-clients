# # McpServerToolAuthorizeResponse

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**allowed** | **bool** |  | [optional]
**reason** | **string** |  | [optional]
**maxAge** | **int** | Single form, allowed answers: seconds for which the MCP server may reuse this answer. 0 when a limit rule counted the call: ask again for every call. | [optional]
**limit** | **object** | With reason limit_exceeded: the rule that refused the call (limit_id, rule, reason, action, scope, window, …). | [optional]
**retryAfter** | **int** | With reason limit_exceeded: seconds until the window of the rule ends. | [optional]
**message** | **string** | With reason limit_exceeded: one sentence for the caller. | [optional]
**needsApproval** | **bool** | With reason limit_exceeded: the rule sends a call above the ceiling to a person. | [optional]
**tier** | **string** | The kind of the tool: one of the six kinds of the LumoAuth Guard. | [optional]
**effect** | **string** |  | [optional]
**subject** | **object** |  | [optional]
**resource** | **object** |  | [optional]
**decisions** | **object** | List form only: tool name to {allowed, reason, tier, effect}. | [optional]

[[Back to Model list]](../../README.md#models) [[Back to API list]](../../README.md#endpoints) [[Back to README]](../../README.md)
