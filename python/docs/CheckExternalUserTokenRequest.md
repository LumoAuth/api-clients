# CheckExternalUserTokenRequest


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**token** | **str** | The token that your identity provider issued. | 
**registration_id** | **int** | The registration to check against. Without it the registration is found by the iss claim of the token. | [optional] 

## Example

```python
from lumoauth_api_client.models.check_external_user_token_request import CheckExternalUserTokenRequest

# TODO update the JSON string below
json = "{}"
# create an instance of CheckExternalUserTokenRequest from a JSON string
check_external_user_token_request_instance = CheckExternalUserTokenRequest.from_json(json)
# print the JSON string representation of the object
print(CheckExternalUserTokenRequest.to_json())

# convert the object into a dict
check_external_user_token_request_dict = check_external_user_token_request_instance.to_dict()
# create an instance of CheckExternalUserTokenRequest from a dict
check_external_user_token_request_from_dict = CheckExternalUserTokenRequest.from_dict(check_external_user_token_request_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


