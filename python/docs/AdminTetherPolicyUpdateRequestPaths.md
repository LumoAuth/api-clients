# AdminTetherPolicyUpdateRequestPaths


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**hash** | **bool** |  | [optional] 
**exclude_content** | **List[str]** |  | [optional] 

## Example

```python
from lumoauth_api_client.models.admin_tether_policy_update_request_paths import AdminTetherPolicyUpdateRequestPaths

# TODO update the JSON string below
json = "{}"
# create an instance of AdminTetherPolicyUpdateRequestPaths from a JSON string
admin_tether_policy_update_request_paths_instance = AdminTetherPolicyUpdateRequestPaths.from_json(json)
# print the JSON string representation of the object
print(AdminTetherPolicyUpdateRequestPaths.to_json())

# convert the object into a dict
admin_tether_policy_update_request_paths_dict = admin_tether_policy_update_request_paths_instance.to_dict()
# create an instance of AdminTetherPolicyUpdateRequestPaths from a dict
admin_tether_policy_update_request_paths_from_dict = AdminTetherPolicyUpdateRequestPaths.from_dict(admin_tether_policy_update_request_paths_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


