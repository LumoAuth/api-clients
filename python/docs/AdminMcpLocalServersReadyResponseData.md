# AdminMcpLocalServersReadyResponseData


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**server_id** | **str** |  | [optional] 
**name** | **str** |  | [optional] 
**resource_uri** | **str** |  | [optional] 
**created** | **bool** | false when the address was registered already | [optional] 

## Example

```python
from lumoauth_api_client.models.admin_mcp_local_servers_ready_response_data import AdminMcpLocalServersReadyResponseData

# TODO update the JSON string below
json = "{}"
# create an instance of AdminMcpLocalServersReadyResponseData from a JSON string
admin_mcp_local_servers_ready_response_data_instance = AdminMcpLocalServersReadyResponseData.from_json(json)
# print the JSON string representation of the object
print(AdminMcpLocalServersReadyResponseData.to_json())

# convert the object into a dict
admin_mcp_local_servers_ready_response_data_dict = admin_mcp_local_servers_ready_response_data_instance.to_dict()
# create an instance of AdminMcpLocalServersReadyResponseData from a dict
admin_mcp_local_servers_ready_response_data_from_dict = AdminMcpLocalServersReadyResponseData.from_dict(admin_mcp_local_servers_ready_response_data_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


