# McpServerRuntimeToolsRequestToolsItem


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**definition** | **object** | The tool as a tools/list result carries it: name, title, description, inputSchema, outputSchema, annotations. | 
**hash** | **str** | The hash that the server computed (sha256:…). LumoAuth computes its own. | [optional] 

## Example

```python
from lumoauth_api_client.models.mcp_server_runtime_tools_request_tools_item import McpServerRuntimeToolsRequestToolsItem

# TODO update the JSON string below
json = "{}"
# create an instance of McpServerRuntimeToolsRequestToolsItem from a JSON string
mcp_server_runtime_tools_request_tools_item_instance = McpServerRuntimeToolsRequestToolsItem.from_json(json)
# print the JSON string representation of the object
print(McpServerRuntimeToolsRequestToolsItem.to_json())

# convert the object into a dict
mcp_server_runtime_tools_request_tools_item_dict = mcp_server_runtime_tools_request_tools_item_instance.to_dict()
# create an instance of McpServerRuntimeToolsRequestToolsItem from a dict
mcp_server_runtime_tools_request_tools_item_from_dict = McpServerRuntimeToolsRequestToolsItem.from_dict(mcp_server_runtime_tools_request_tools_item_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


