# McpServerRuntimeToolsRequestClient


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**name** | **str** |  | [optional] 
**version** | **str** |  | [optional] 

## Example

```python
from lumoauth_api_client.models.mcp_server_runtime_tools_request_client import McpServerRuntimeToolsRequestClient

# TODO update the JSON string below
json = "{}"
# create an instance of McpServerRuntimeToolsRequestClient from a JSON string
mcp_server_runtime_tools_request_client_instance = McpServerRuntimeToolsRequestClient.from_json(json)
# print the JSON string representation of the object
print(McpServerRuntimeToolsRequestClient.to_json())

# convert the object into a dict
mcp_server_runtime_tools_request_client_dict = mcp_server_runtime_tools_request_client_instance.to_dict()
# create an instance of McpServerRuntimeToolsRequestClient from a dict
mcp_server_runtime_tools_request_client_from_dict = McpServerRuntimeToolsRequestClient.from_dict(mcp_server_runtime_tools_request_client_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


