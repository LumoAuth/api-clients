# AdminMcpServersUserGrantsListResponseDataItem


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**user_id** | **str** |  | [optional] 
**all_tools** | **bool** | The user may call every tool of the server. | [optional] 
**tools** | **List[str]** | Tools granted one by one. | [optional] 

## Example

```python
from lumoauth_api_client.models.admin_mcp_servers_user_grants_list_response_data_item import AdminMcpServersUserGrantsListResponseDataItem

# TODO update the JSON string below
json = "{}"
# create an instance of AdminMcpServersUserGrantsListResponseDataItem from a JSON string
admin_mcp_servers_user_grants_list_response_data_item_instance = AdminMcpServersUserGrantsListResponseDataItem.from_json(json)
# print the JSON string representation of the object
print(AdminMcpServersUserGrantsListResponseDataItem.to_json())

# convert the object into a dict
admin_mcp_servers_user_grants_list_response_data_item_dict = admin_mcp_servers_user_grants_list_response_data_item_instance.to_dict()
# create an instance of AdminMcpServersUserGrantsListResponseDataItem from a dict
admin_mcp_servers_user_grants_list_response_data_item_from_dict = AdminMcpServersUserGrantsListResponseDataItem.from_dict(admin_mcp_servers_user_grants_list_response_data_item_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


