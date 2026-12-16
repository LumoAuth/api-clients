# AdminMcpServersUserGrantsSetResponseData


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
from lumoauth_api_client.models.admin_mcp_servers_user_grants_set_response_data import AdminMcpServersUserGrantsSetResponseData

# TODO update the JSON string below
json = "{}"
# create an instance of AdminMcpServersUserGrantsSetResponseData from a JSON string
admin_mcp_servers_user_grants_set_response_data_instance = AdminMcpServersUserGrantsSetResponseData.from_json(json)
# print the JSON string representation of the object
print(AdminMcpServersUserGrantsSetResponseData.to_json())

# convert the object into a dict
admin_mcp_servers_user_grants_set_response_data_dict = admin_mcp_servers_user_grants_set_response_data_instance.to_dict()
# create an instance of AdminMcpServersUserGrantsSetResponseData from a dict
admin_mcp_servers_user_grants_set_response_data_from_dict = AdminMcpServersUserGrantsSetResponseData.from_dict(admin_mcp_servers_user_grants_set_response_data_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


