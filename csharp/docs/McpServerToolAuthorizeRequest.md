# LumoAuth.ApiClient.Model.McpServerToolAuthorizeRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**Subject** | [**McpServerToolAuthorizeRequestSubject**](McpServerToolAuthorizeRequestSubject.md) |  | 
**Tool** | **string** |  | [optional] 
**Tools** | **List&lt;string&gt;** | Several tools at once, for filtering a tool list. Use &#x60;tool&#x60; or &#x60;tools&#x60;, not both. | [optional] 
**Approval** | **string** | The MCP server found a person&#39;s approval for this call in the caller&#39;s token (for a tool whose rule is &#x60;ask&#x60;). | [optional] 
**OnBehalfOf** | **string** | Single form, agent subject: the user whom the agent acts for (the &#x60;sub&#x60; of a delegated token). Limit rules with the scope &#x60;user&#x60; count per this user. | [optional] 
**Actor** | [**McpServerToolAuthorizeRequestActor**](McpServerToolAuthorizeRequestActor.md) |  | [optional] 
**Amount** | **string** | Single form: the amount of the call, for limit rules that sum amounts. With &#x60;currency&#x60;. | [optional] 
**Currency** | **string** |  | [optional] 
**TaskId** | **string** | Single form: the task of the call, for limit rules per task. | [optional] 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)

