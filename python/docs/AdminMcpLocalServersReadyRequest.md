# AdminMcpLocalServersReadyRequest


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**resource_uri** | **str** | A loopback address: localhost, 127.0.0.1 or [::1]. | 
**name** | **str** | Name of a new server. Ignored when the address is registered already. | [optional] 
**tool_policy_presets** | **List[str]** | Rules of a new server. Without it, tools that only read are open to everyone who can sign in. Ignored when the address is registered already. | [optional] 

## Example

```python
from lumoauth_api_client.models.admin_mcp_local_servers_ready_request import AdminMcpLocalServersReadyRequest

# TODO update the JSON string below
json = "{}"
# create an instance of AdminMcpLocalServersReadyRequest from a JSON string
admin_mcp_local_servers_ready_request_instance = AdminMcpLocalServersReadyRequest.from_json(json)
# print the JSON string representation of the object
print(AdminMcpLocalServersReadyRequest.to_json())

# convert the object into a dict
admin_mcp_local_servers_ready_request_dict = admin_mcp_local_servers_ready_request_instance.to_dict()
# create an instance of AdminMcpLocalServersReadyRequest from a dict
admin_mcp_local_servers_ready_request_from_dict = AdminMcpLocalServersReadyRequest.from_dict(admin_mcp_local_servers_ready_request_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


