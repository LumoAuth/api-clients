# AdminMcpServersToolsListResponseKindsItem


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**kind** | **str** |  | [optional] 
**label** | **str** |  | [optional] 
**meaning** | **str** |  | [optional] 
**effects** | **List[str]** | The rule values that the kind may have. | [optional] 
**follows_write** | **bool** | True for execute, external and admin: the kind uses the rule for write while it has no rule of its own. | [optional] 
**rule** | **str** | The rule of the kind on this server now. | [optional] 

## Example

```python
from lumoauth_api_client.models.admin_mcp_servers_tools_list_response_kinds_item import AdminMcpServersToolsListResponseKindsItem

# TODO update the JSON string below
json = "{}"
# create an instance of AdminMcpServersToolsListResponseKindsItem from a JSON string
admin_mcp_servers_tools_list_response_kinds_item_instance = AdminMcpServersToolsListResponseKindsItem.from_json(json)
# print the JSON string representation of the object
print(AdminMcpServersToolsListResponseKindsItem.to_json())

# convert the object into a dict
admin_mcp_servers_tools_list_response_kinds_item_dict = admin_mcp_servers_tools_list_response_kinds_item_instance.to_dict()
# create an instance of AdminMcpServersToolsListResponseKindsItem from a dict
admin_mcp_servers_tools_list_response_kinds_item_from_dict = AdminMcpServersToolsListResponseKindsItem.from_dict(admin_mcp_servers_tools_list_response_kinds_item_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


