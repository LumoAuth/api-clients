# McpServerToolAuthorizeRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**subject** | [**models::McpServerToolAuthorizeRequestSubject**](McpServerToolAuthorizeRequestSubject.md) |  | 
**tool** | Option<**String**> |  | [optional]
**tools** | Option<**Vec<String>**> | Several tools at once, for filtering a tool list. Use `tool` or `tools`, not both. | [optional]
**approval** | Option<**String**> | The MCP server found a person's approval for this call in the caller's token (for a tool whose rule is `ask`). | [optional]
**on_behalf_of** | Option<**String**> | Single form, agent subject: the user whom the agent acts for (the `sub` of a delegated token). Limit rules with the scope `user` count per this user. | [optional]
**actor** | Option<[**models::McpServerToolAuthorizeRequestActor**](McpServerToolAuthorizeRequestActor.md)> |  | [optional]
**amount** | Option<**String**> | Single form: the amount of the call, for limit rules that sum amounts. With `currency`. | [optional]
**currency** | Option<**String**> |  | [optional]
**task_id** | Option<**String**> | Single form: the task of the call, for limit rules per task. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


