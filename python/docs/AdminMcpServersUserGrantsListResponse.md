# AdminMcpServersUserGrantsListResponse


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**data** | [**List[AdminMcpServersUserGrantsListResponseDataItem]**](AdminMcpServersUserGrantsListResponseDataItem.md) |  | [optional] 
**server_id** | **str** |  | [optional] 

## Example

```python
from lumoauth_api_client.models.admin_mcp_servers_user_grants_list_response import AdminMcpServersUserGrantsListResponse

# TODO update the JSON string below
json = "{}"
# create an instance of AdminMcpServersUserGrantsListResponse from a JSON string
admin_mcp_servers_user_grants_list_response_instance = AdminMcpServersUserGrantsListResponse.from_json(json)
# print the JSON string representation of the object
print(AdminMcpServersUserGrantsListResponse.to_json())

# convert the object into a dict
admin_mcp_servers_user_grants_list_response_dict = admin_mcp_servers_user_grants_list_response_instance.to_dict()
# create an instance of AdminMcpServersUserGrantsListResponse from a dict
admin_mcp_servers_user_grants_list_response_from_dict = AdminMcpServersUserGrantsListResponse.from_dict(admin_mcp_servers_user_grants_list_response_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


