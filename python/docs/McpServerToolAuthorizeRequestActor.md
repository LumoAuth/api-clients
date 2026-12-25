# McpServerToolAuthorizeRequestActor

Single form, user subject: the agent that acts for the user (`act.sub` of the token), when the question is about the user. Limit rules are then counted for this agent, with the subject as the user.

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**type** | **str** |  | [optional] 
**id** | **str** |  | [optional] 

## Example

```python
from lumoauth_api_client.models.mcp_server_tool_authorize_request_actor import McpServerToolAuthorizeRequestActor

# TODO update the JSON string below
json = "{}"
# create an instance of McpServerToolAuthorizeRequestActor from a JSON string
mcp_server_tool_authorize_request_actor_instance = McpServerToolAuthorizeRequestActor.from_json(json)
# print the JSON string representation of the object
print(McpServerToolAuthorizeRequestActor.to_json())

# convert the object into a dict
mcp_server_tool_authorize_request_actor_dict = mcp_server_tool_authorize_request_actor_instance.to_dict()
# create an instance of McpServerToolAuthorizeRequestActor from a dict
mcp_server_tool_authorize_request_actor_from_dict = McpServerToolAuthorizeRequestActor.from_dict(mcp_server_tool_authorize_request_actor_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


