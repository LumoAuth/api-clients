# AdminTetherPolicyUpdateRequest


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**version** | **int** | The version the change was made from. When the stored version is another one, nothing is changed and the answer is 409. Without it there is no such check. | [optional] 
**categories** | **Dict[str, str]** | Category &#x3D;&gt; level. Categories: sessions, prompts, shell, shell_output, file_reads, file_edits, mcp, web, skills, subagents, model, other. | [optional] 
**limits** | [**AdminTetherPolicyUpdateRequestLimits**](AdminTetherPolicyUpdateRequestLimits.md) |  | [optional] 
**redaction** | [**AdminTetherPolicyUpdateRequestRedaction**](AdminTetherPolicyUpdateRequestRedaction.md) |  | [optional] 
**paths** | [**AdminTetherPolicyUpdateRequestPaths**](AdminTetherPolicyUpdateRequestPaths.md) |  | [optional] 
**tools** | **Dict[str, bool]** | Coding tool &#x3D;&gt; recorded or not. | [optional] 
**notice** | [**AdminTetherPolicyUpdateRequestNotice**](AdminTetherPolicyUpdateRequestNotice.md) |  | [optional] 

## Example

```python
from lumoauth_api_client.models.admin_tether_policy_update_request import AdminTetherPolicyUpdateRequest

# TODO update the JSON string below
json = "{}"
# create an instance of AdminTetherPolicyUpdateRequest from a JSON string
admin_tether_policy_update_request_instance = AdminTetherPolicyUpdateRequest.from_json(json)
# print the JSON string representation of the object
print(AdminTetherPolicyUpdateRequest.to_json())

# convert the object into a dict
admin_tether_policy_update_request_dict = admin_tether_policy_update_request_instance.to_dict()
# create an instance of AdminTetherPolicyUpdateRequest from a dict
admin_tether_policy_update_request_from_dict = AdminTetherPolicyUpdateRequest.from_dict(admin_tether_policy_update_request_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


