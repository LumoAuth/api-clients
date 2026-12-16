# AdminMcpServersUserGrantsRemoveResponseData


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**user_id** | **str** |  | [optional] 
**server_id** | **str** |  | [optional] 
**all_tools** | **bool** |  | [optional] 
**tools** | **List[str]** |  | [optional] 
**added** | **List[str]** |  | [optional] 
**removed** | **List[str]** |  | [optional] 

## Example

```python
from lumoauth_api_client.models.admin_mcp_servers_user_grants_remove_response_data import AdminMcpServersUserGrantsRemoveResponseData

# TODO update the JSON string below
json = "{}"
# create an instance of AdminMcpServersUserGrantsRemoveResponseData from a JSON string
admin_mcp_servers_user_grants_remove_response_data_instance = AdminMcpServersUserGrantsRemoveResponseData.from_json(json)
# print the JSON string representation of the object
print(AdminMcpServersUserGrantsRemoveResponseData.to_json())

# convert the object into a dict
admin_mcp_servers_user_grants_remove_response_data_dict = admin_mcp_servers_user_grants_remove_response_data_instance.to_dict()
# create an instance of AdminMcpServersUserGrantsRemoveResponseData from a dict
admin_mcp_servers_user_grants_remove_response_data_from_dict = AdminMcpServersUserGrantsRemoveResponseData.from_dict(admin_mcp_servers_user_grants_remove_response_data_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


