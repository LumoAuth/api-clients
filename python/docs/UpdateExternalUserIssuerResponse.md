# UpdateExternalUserIssuerResponse


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**data** | **object** | A registration: id, name, issuer, keySource (jwks, jwks_uri or metadata), jwks, jwksUri, audiences, authorizedParties, requiredClaims, agentIds, scopes, maxTokenAgeSeconds, tokenLifetimeSeconds, maxUsers, users (accounts created so far), displayClaim, enabled, createdAt, updatedAt. | [optional] 
**changed** | **List[str]** |  | [optional] 
**revoked_tokens** | **int** |  | [optional] 

## Example

```python
from lumoauth_api_client.models.update_external_user_issuer_response import UpdateExternalUserIssuerResponse

# TODO update the JSON string below
json = "{}"
# create an instance of UpdateExternalUserIssuerResponse from a JSON string
update_external_user_issuer_response_instance = UpdateExternalUserIssuerResponse.from_json(json)
# print the JSON string representation of the object
print(UpdateExternalUserIssuerResponse.to_json())

# convert the object into a dict
update_external_user_issuer_response_dict = update_external_user_issuer_response_instance.to_dict()
# create an instance of UpdateExternalUserIssuerResponse from a dict
update_external_user_issuer_response_from_dict = UpdateExternalUserIssuerResponse.from_dict(update_external_user_issuer_response_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


