# AdminTetherTokensCreateRequest


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**name** | **str** |  | 
**expires_in_days** | **int** |  | [optional] [default to 30]
**max_uses** | **int** | How many computers can enroll with it. null: no limit. | [optional] 

## Example

```python
from lumoauth_api_client.models.admin_tether_tokens_create_request import AdminTetherTokensCreateRequest

# TODO update the JSON string below
json = "{}"
# create an instance of AdminTetherTokensCreateRequest from a JSON string
admin_tether_tokens_create_request_instance = AdminTetherTokensCreateRequest.from_json(json)
# print the JSON string representation of the object
print(AdminTetherTokensCreateRequest.to_json())

# convert the object into a dict
admin_tether_tokens_create_request_dict = admin_tether_tokens_create_request_instance.to_dict()
# create an instance of AdminTetherTokensCreateRequest from a dict
admin_tether_tokens_create_request_from_dict = AdminTetherTokensCreateRequest.from_dict(admin_tether_tokens_create_request_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


