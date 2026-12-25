# McpServerToolAuthorizeRequest


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**subject** | [**McpServerToolAuthorizeRequestSubject**](McpServerToolAuthorizeRequestSubject.md) |  | [default to undefined]
**tool** | **string** |  | [optional] [default to undefined]
**tools** | **Array&lt;string&gt;** | Several tools at once, for filtering a tool list. Use &#x60;tool&#x60; or &#x60;tools&#x60;, not both. | [optional] [default to undefined]
**approval** | **string** | The MCP server found a person\&#39;s approval for this call in the caller\&#39;s token (for a tool whose rule is &#x60;ask&#x60;). | [optional] [default to undefined]
**on_behalf_of** | **string** | Single form, agent subject: the user whom the agent acts for (the &#x60;sub&#x60; of a delegated token). Limit rules with the scope &#x60;user&#x60; count per this user. | [optional] [default to undefined]
**actor** | [**McpServerToolAuthorizeRequestActor**](McpServerToolAuthorizeRequestActor.md) |  | [optional] [default to undefined]
**amount** | **string** | Single form: the amount of the call, for limit rules that sum amounts. With &#x60;currency&#x60;. | [optional] [default to undefined]
**currency** | **string** |  | [optional] [default to undefined]
**task_id** | **string** | Single form: the task of the call, for limit rules per task. | [optional] [default to undefined]

## Example

```typescript
import { McpServerToolAuthorizeRequest } from '@lumoauth/api-client';

const instance: McpServerToolAuthorizeRequest = {
    subject,
    tool,
    tools,
    approval,
    on_behalf_of,
    actor,
    amount,
    currency,
    task_id,
};
```

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)
