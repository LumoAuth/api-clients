# AdminTetherDevicesListResponse


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**data** | **List[Dict[str, object]]** |  | [optional] 
**pagination** | **Dict[str, object]** |  | [optional] 

## Example

```python
from lumoauth_api_client.models.admin_tether_devices_list_response import AdminTetherDevicesListResponse

# TODO update the JSON string below
json = "{}"
# create an instance of AdminTetherDevicesListResponse from a JSON string
admin_tether_devices_list_response_instance = AdminTetherDevicesListResponse.from_json(json)
# print the JSON string representation of the object
print(AdminTetherDevicesListResponse.to_json())

# convert the object into a dict
admin_tether_devices_list_response_dict = admin_tether_devices_list_response_instance.to_dict()
# create an instance of AdminTetherDevicesListResponse from a dict
admin_tether_devices_list_response_from_dict = AdminTetherDevicesListResponse.from_dict(admin_tether_devices_list_response_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


