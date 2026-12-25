# AdminMcpServersToolsApproveRequest


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**tools** | [**List[AdminMcpServersToolsApproveRequestToolsItem]**](AdminMcpServersToolsApproveRequestToolsItem.md) |  | [optional] 
**all** | **bool** | Approve every waiting definition. Needs &#x60;waiting_version&#x60;. Use &#x60;tools&#x60; or &#x60;all&#x60;, not both. | [optional] 
**waiting_version** | **str** | With &#x60;all&#x60;: the &#x60;waiting_version&#x60; of the tool list that was reviewed. | [optional] 

## Example

```python
from lumoauth_api_client.models.admin_mcp_servers_tools_approve_request import AdminMcpServersToolsApproveRequest

# TODO update the JSON string below
json = "{}"
# create an instance of AdminMcpServersToolsApproveRequest from a JSON string
admin_mcp_servers_tools_approve_request_instance = AdminMcpServersToolsApproveRequest.from_json(json)
# print the JSON string representation of the object
print(AdminMcpServersToolsApproveRequest.to_json())

# convert the object into a dict
admin_mcp_servers_tools_approve_request_dict = admin_mcp_servers_tools_approve_request_instance.to_dict()
# create an instance of AdminMcpServersToolsApproveRequest from a dict
admin_mcp_servers_tools_approve_request_from_dict = AdminMcpServersToolsApproveRequest.from_dict(admin_mcp_servers_tools_approve_request_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


