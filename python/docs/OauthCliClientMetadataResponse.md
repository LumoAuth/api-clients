# OauthCliClientMetadataResponse


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**client_id** | **str** | The address of this document. | [optional] 
**client_name** | **str** |  | [optional] 
**application_type** | **str** |  | [optional] 
**redirect_uris** | **List[str]** | Loopback addresses; the tool listens on a port that the system picks. | [optional] 
**grant_types** | **List[str]** |  | [optional] 
**response_types** | **List[str]** |  | [optional] 
**token_endpoint_auth_method** | **str** |  | [optional] 

## Example

```python
from lumoauth_api_client.models.oauth_cli_client_metadata_response import OauthCliClientMetadataResponse

# TODO update the JSON string below
json = "{}"
# create an instance of OauthCliClientMetadataResponse from a JSON string
oauth_cli_client_metadata_response_instance = OauthCliClientMetadataResponse.from_json(json)
# print the JSON string representation of the object
print(OauthCliClientMetadataResponse.to_json())

# convert the object into a dict
oauth_cli_client_metadata_response_dict = oauth_cli_client_metadata_response_instance.to_dict()
# create an instance of OauthCliClientMetadataResponse from a dict
oauth_cli_client_metadata_response_from_dict = OauthCliClientMetadataResponse.from_dict(oauth_cli_client_metadata_response_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


