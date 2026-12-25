# McpServerToolAuthorizeResponse


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**allowed** | **bool** |  | [optional] 
**reason** | **str** |  | [optional] 
**max_age** | **int** | Single form, allowed answers: seconds for which the MCP server may reuse this answer. 0 when a limit rule counted the call: ask again for every call. | [optional] 
**limit** | **object** | With reason limit_exceeded: the rule that refused the call (limit_id, rule, reason, action, scope, window, …). | [optional] 
**retry_after** | **int** | With reason limit_exceeded: seconds until the window of the rule ends. | [optional] 
**message** | **str** | With reason limit_exceeded: one sentence for the caller. | [optional] 
**needs_approval** | **bool** | With reason limit_exceeded: the rule sends a call above the ceiling to a person. | [optional] 
**tier** | **str** | The kind of the tool: one of the six kinds of the LumoAuth Guard. | [optional] 
**effect** | **str** |  | [optional] 
**subject** | **object** |  | [optional] 
**resource** | **object** |  | [optional] 
**decisions** | **object** | List form only: tool name to {allowed, reason, tier, effect}. | [optional] 

## Example

```python
from lumoauth_api_client.models.mcp_server_tool_authorize_response import McpServerToolAuthorizeResponse

# TODO update the JSON string below
json = "{}"
# create an instance of McpServerToolAuthorizeResponse from a JSON string
mcp_server_tool_authorize_response_instance = McpServerToolAuthorizeResponse.from_json(json)
# print the JSON string representation of the object
print(McpServerToolAuthorizeResponse.to_json())

# convert the object into a dict
mcp_server_tool_authorize_response_dict = mcp_server_tool_authorize_response_instance.to_dict()
# create an instance of McpServerToolAuthorizeResponse from a dict
mcp_server_tool_authorize_response_from_dict = McpServerToolAuthorizeResponse.from_dict(mcp_server_tool_authorize_response_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


