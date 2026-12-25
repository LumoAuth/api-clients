# McpServerRuntimeToolsResponse


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**mode** | **str** |  | [optional] 
**baseline_created** | **bool** |  | [optional] 
**tools** | [**List[McpServerRuntimeToolsResponseToolsItem]**](McpServerRuntimeToolsResponseToolsItem.md) |  | [optional] 
**rejected** | **List[object]** |  | [optional] 
**review_url** | **str** |  | [optional] 

## Example

```python
from lumoauth_api_client.models.mcp_server_runtime_tools_response import McpServerRuntimeToolsResponse

# TODO update the JSON string below
json = "{}"
# create an instance of McpServerRuntimeToolsResponse from a JSON string
mcp_server_runtime_tools_response_instance = McpServerRuntimeToolsResponse.from_json(json)
# print the JSON string representation of the object
print(McpServerRuntimeToolsResponse.to_json())

# convert the object into a dict
mcp_server_runtime_tools_response_dict = mcp_server_runtime_tools_response_instance.to_dict()
# create an instance of McpServerRuntimeToolsResponse from a dict
mcp_server_runtime_tools_response_from_dict = McpServerRuntimeToolsResponse.from_dict(mcp_server_runtime_tools_response_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


