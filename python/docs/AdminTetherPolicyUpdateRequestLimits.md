# AdminTetherPolicyUpdateRequestLimits


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**field_bytes** | **int** |  | [optional] 
**prompt_bytes** | **int** |  | [optional] 

## Example

```python
from lumoauth_api_client.models.admin_tether_policy_update_request_limits import AdminTetherPolicyUpdateRequestLimits

# TODO update the JSON string below
json = "{}"
# create an instance of AdminTetherPolicyUpdateRequestLimits from a JSON string
admin_tether_policy_update_request_limits_instance = AdminTetherPolicyUpdateRequestLimits.from_json(json)
# print the JSON string representation of the object
print(AdminTetherPolicyUpdateRequestLimits.to_json())

# convert the object into a dict
admin_tether_policy_update_request_limits_dict = admin_tether_policy_update_request_limits_instance.to_dict()
# create an instance of AdminTetherPolicyUpdateRequestLimits from a dict
admin_tether_policy_update_request_limits_from_dict = AdminTetherPolicyUpdateRequestLimits.from_dict(admin_tether_policy_update_request_limits_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


