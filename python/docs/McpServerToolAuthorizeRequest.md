# McpServerToolAuthorizeRequest


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**subject** | [**McpServerToolAuthorizeRequestSubject**](McpServerToolAuthorizeRequestSubject.md) |  | 
**tool** | **str** |  | [optional] 
**tools** | **List[str]** | Several tools at once, for filtering a tool list. Use &#x60;tool&#x60; or &#x60;tools&#x60;, not both. | [optional] 
**approval** | **str** | The MCP server found a person&#39;s approval for this call in the caller&#39;s token (for a tool whose rule is &#x60;ask&#x60;). | [optional] 
**on_behalf_of** | **str** | Single form, agent subject: the user whom the agent acts for (the &#x60;sub&#x60; of a delegated token). Limit rules with the scope &#x60;user&#x60; count per this user. | [optional] 
**actor** | [**McpServerToolAuthorizeRequestActor**](McpServerToolAuthorizeRequestActor.md) |  | [optional] 
**amount** | **str** | Single form: the amount of the call, for limit rules that sum amounts. With &#x60;currency&#x60;. | [optional] 
**currency** | **str** |  | [optional] 
**task_id** | **str** | Single form: the task of the call, for limit rules per task. | [optional] 

## Example

```python
from lumoauth_api_client.models.mcp_server_tool_authorize_request import McpServerToolAuthorizeRequest

# TODO update the JSON string below
json = "{}"
# create an instance of McpServerToolAuthorizeRequest from a JSON string
mcp_server_tool_authorize_request_instance = McpServerToolAuthorizeRequest.from_json(json)
# print the JSON string representation of the object
print(McpServerToolAuthorizeRequest.to_json())

# convert the object into a dict
mcp_server_tool_authorize_request_dict = mcp_server_tool_authorize_request_instance.to_dict()
# create an instance of McpServerToolAuthorizeRequest from a dict
mcp_server_tool_authorize_request_from_dict = McpServerToolAuthorizeRequest.from_dict(mcp_server_tool_authorize_request_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


