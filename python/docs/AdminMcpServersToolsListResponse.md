# AdminMcpServersToolsListResponse


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**data** | [**List[AdminMcpServersToolsListResponseDataItem]**](AdminMcpServersToolsListResponseDataItem.md) |  | [optional] 
**server_id** | **str** |  | [optional] 
**pinning_mode** | **str** |  | [optional] 
**kinds** | [**List[AdminMcpServersToolsListResponseKindsItem]**](AdminMcpServersToolsListResponseKindsItem.md) | The six kinds in the order of the LumoAuth Guard, with its label and sentence for each, word for word. | [optional] 
**baseline_at** | **datetime** |  | [optional] 
**hash_form** | **str** |  | [optional] 

## Example

```python
from lumoauth_api_client.models.admin_mcp_servers_tools_list_response import AdminMcpServersToolsListResponse

# TODO update the JSON string below
json = "{}"
# create an instance of AdminMcpServersToolsListResponse from a JSON string
admin_mcp_servers_tools_list_response_instance = AdminMcpServersToolsListResponse.from_json(json)
# print the JSON string representation of the object
print(AdminMcpServersToolsListResponse.to_json())

# convert the object into a dict
admin_mcp_servers_tools_list_response_dict = admin_mcp_servers_tools_list_response_instance.to_dict()
# create an instance of AdminMcpServersToolsListResponse from a dict
admin_mcp_servers_tools_list_response_from_dict = AdminMcpServersToolsListResponse.from_dict(admin_mcp_servers_tools_list_response_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


