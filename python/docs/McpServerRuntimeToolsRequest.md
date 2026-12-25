# McpServerRuntimeToolsRequest


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**tools** | [**List[McpServerRuntimeToolsRequestToolsItem]**](McpServerRuntimeToolsRequestToolsItem.md) |  | 
**complete** | **bool** | Whether the list is every tool that the server serves. Default true. | [optional] 
**client** | [**McpServerRuntimeToolsRequestClient**](McpServerRuntimeToolsRequestClient.md) |  | [optional] 

## Example

```python
from lumoauth_api_client.models.mcp_server_runtime_tools_request import McpServerRuntimeToolsRequest

# TODO update the JSON string below
json = "{}"
# create an instance of McpServerRuntimeToolsRequest from a JSON string
mcp_server_runtime_tools_request_instance = McpServerRuntimeToolsRequest.from_json(json)
# print the JSON string representation of the object
print(McpServerRuntimeToolsRequest.to_json())

# convert the object into a dict
mcp_server_runtime_tools_request_dict = mcp_server_runtime_tools_request_instance.to_dict()
# create an instance of McpServerRuntimeToolsRequest from a dict
mcp_server_runtime_tools_request_from_dict = McpServerRuntimeToolsRequest.from_dict(mcp_server_runtime_tools_request_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


