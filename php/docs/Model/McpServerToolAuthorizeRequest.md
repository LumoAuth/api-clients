# # McpServerToolAuthorizeRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**subject** | [**\LumoAuth\ApiClient\Model\McpServerToolAuthorizeRequestSubject**](McpServerToolAuthorizeRequestSubject.md) |  |
**tool** | **string** |  | [optional]
**tools** | **string[]** | Several tools at once, for filtering a tool list. Use &#x60;tool&#x60; or &#x60;tools&#x60;, not both. | [optional]
**approval** | **string** | The MCP server found a person&#39;s approval for this call in the caller&#39;s token (for a tool whose rule is &#x60;ask&#x60;). | [optional]
**onBehalfOf** | **string** | Single form, agent subject: the user whom the agent acts for (the &#x60;sub&#x60; of a delegated token). Limit rules with the scope &#x60;user&#x60; count per this user. | [optional]
**actor** | [**\LumoAuth\ApiClient\Model\McpServerToolAuthorizeRequestActor**](McpServerToolAuthorizeRequestActor.md) |  | [optional]
**amount** | **string** | Single form: the amount of the call, for limit rules that sum amounts. With &#x60;currency&#x60;. | [optional]
**currency** | **string** |  | [optional]
**taskId** | **string** | Single form: the task of the call, for limit rules per task. | [optional]

[[Back to Model list]](../../README.md#models) [[Back to API list]](../../README.md#endpoints) [[Back to README]](../../README.md)
