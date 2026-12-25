# AdminMcpServersToolsApproveResponseData


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**approved** | **List[str]** |  | [optional] 
**server_id** | **str** |  | [optional] 

## Example

```python
from lumoauth_api_client.models.admin_mcp_servers_tools_approve_response_data import AdminMcpServersToolsApproveResponseData

# TODO update the JSON string below
json = "{}"
# create an instance of AdminMcpServersToolsApproveResponseData from a JSON string
admin_mcp_servers_tools_approve_response_data_instance = AdminMcpServersToolsApproveResponseData.from_json(json)
# print the JSON string representation of the object
print(AdminMcpServersToolsApproveResponseData.to_json())

# convert the object into a dict
admin_mcp_servers_tools_approve_response_data_dict = admin_mcp_servers_tools_approve_response_data_instance.to_dict()
# create an instance of AdminMcpServersToolsApproveResponseData from a dict
admin_mcp_servers_tools_approve_response_data_from_dict = AdminMcpServersToolsApproveResponseData.from_dict(admin_mcp_servers_tools_approve_response_data_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


