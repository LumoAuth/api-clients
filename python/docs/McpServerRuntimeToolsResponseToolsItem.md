# McpServerRuntimeToolsResponseToolsItem


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**name** | **str** |  | [optional] 
**hash** | **str** |  | [optional] 
**approved_hash** | **str** |  | [optional] 
**approved** | **bool** |  | [optional] 
**grantable** | **bool** | Only present, as false, for a tool whose name is longer than 80 bytes of UTF-8 or holds \&quot;/\&quot;, \&quot;:\&quot;, \&quot;#\&quot; or \&quot;*\&quot;. LumoAuth records such a tool and never approves or grants it. | [optional] 
**not_grantable_reason** | **str** |  | [optional] 
**message** | **str** |  | [optional] 

## Example

```python
from lumoauth_api_client.models.mcp_server_runtime_tools_response_tools_item import McpServerRuntimeToolsResponseToolsItem

# TODO update the JSON string below
json = "{}"
# create an instance of McpServerRuntimeToolsResponseToolsItem from a JSON string
mcp_server_runtime_tools_response_tools_item_instance = McpServerRuntimeToolsResponseToolsItem.from_json(json)
# print the JSON string representation of the object
print(McpServerRuntimeToolsResponseToolsItem.to_json())

# convert the object into a dict
mcp_server_runtime_tools_response_tools_item_dict = mcp_server_runtime_tools_response_tools_item_instance.to_dict()
# create an instance of McpServerRuntimeToolsResponseToolsItem from a dict
mcp_server_runtime_tools_response_tools_item_from_dict = McpServerRuntimeToolsResponseToolsItem.from_dict(mcp_server_runtime_tools_response_tools_item_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


