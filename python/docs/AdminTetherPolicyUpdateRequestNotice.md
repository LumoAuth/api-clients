# AdminTetherPolicyUpdateRequestNotice


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**enabled** | **bool** | Tell the developer that the coding tool is recorded. | [optional] 

## Example

```python
from lumoauth_api_client.models.admin_tether_policy_update_request_notice import AdminTetherPolicyUpdateRequestNotice

# TODO update the JSON string below
json = "{}"
# create an instance of AdminTetherPolicyUpdateRequestNotice from a JSON string
admin_tether_policy_update_request_notice_instance = AdminTetherPolicyUpdateRequestNotice.from_json(json)
# print the JSON string representation of the object
print(AdminTetherPolicyUpdateRequestNotice.to_json())

# convert the object into a dict
admin_tether_policy_update_request_notice_dict = admin_tether_policy_update_request_notice_instance.to_dict()
# create an instance of AdminTetherPolicyUpdateRequestNotice from a dict
admin_tether_policy_update_request_notice_from_dict = AdminTetherPolicyUpdateRequestNotice.from_dict(admin_tether_policy_update_request_notice_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


