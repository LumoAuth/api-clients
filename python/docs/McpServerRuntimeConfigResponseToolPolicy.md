# McpServerRuntimeConfigResponseToolPolicy


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**enabled** | **bool** |  | [optional] 
**rules** | **object** | The rule of each of the six kinds: read, write, execute, external, destructive, admin. | [optional] 

## Example

```python
from lumoauth_api_client.models.mcp_server_runtime_config_response_tool_policy import McpServerRuntimeConfigResponseToolPolicy

# TODO update the JSON string below
json = "{}"
# create an instance of McpServerRuntimeConfigResponseToolPolicy from a JSON string
mcp_server_runtime_config_response_tool_policy_instance = McpServerRuntimeConfigResponseToolPolicy.from_json(json)
# print the JSON string representation of the object
print(McpServerRuntimeConfigResponseToolPolicy.to_json())

# convert the object into a dict
mcp_server_runtime_config_response_tool_policy_dict = mcp_server_runtime_config_response_tool_policy_instance.to_dict()
# create an instance of McpServerRuntimeConfigResponseToolPolicy from a dict
mcp_server_runtime_config_response_tool_policy_from_dict = McpServerRuntimeConfigResponseToolPolicy.from_dict(mcp_server_runtime_config_response_tool_policy_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


