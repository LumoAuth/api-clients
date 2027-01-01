# CreateExternalUserIssuerRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**Name** | **string** | A name for your own lists and the audit log, at most 100 characters. | 
**Issuer** | **string** | The iss value of the tokens: an https address without query or fragment, at most 255 characters. It is compared with a token character for character and cannot be changed later. An issuer of LumoAuth itself is refused. | 
**Jwks** | Pointer to **map[string]interface{}** | The public keys as a JSON Web Key Set (RSA and EC keys; a private or shared key is refused). Send null to use jwksUri or the metadata of the issuer instead. | [optional] 
**JwksUri** | Pointer to **NullableString** | The https address of the JSON Web Key Set. Used when jwks is null. When both are null the keys are read from the metadata of the issuer, and only when that document names the same issuer. | [optional] 
**Audiences** | **[]string** | One to ten exact strings. The aud claim of a token must hold one of them. | 
**AuthorizedParties** | Pointer to **[]string** | Exact strings. When the list is not empty, the azp claim of a token must be one of them. | [optional] 
**RequiredClaims** | Pointer to [**[]CreateExternalUserIssuerRequestRequiredClaimsItem**](CreateExternalUserIssuerRequestRequiredClaimsItem.md) | At most five pairs {\&quot;claim\&quot;: …, \&quot;value\&quot;: …}. A token must carry each claim with exactly this text value. | [optional] 
**AgentIds** | Pointer to **[]string** | The agents of this organization that may exchange a token of this issuer. An empty list means that no agent can. Each agent needs \&quot;Act on behalf of users\&quot; switched on before it is added. | [optional] 
**Scopes** | **[]string** | One to one hundred scope values in the form resource:action, without wildcards. An agent gets a scope only when its own capabilities cover it and this list names it. You can list only scopes that you may give to an agent yourself. | 
**MaxTokenAgeSeconds** | Pointer to **int32** | A token that was issued longer ago than this is refused: 60 to 3,600, default 600. | [optional] 
**TokenLifetimeSeconds** | Pointer to **int32** | The longest lifetime of a token that an agent gets: 60 to 3,600, default 900. | [optional] 
**MaxUsers** | Pointer to **int32** | The most accounts that this registration may create: 1 to 100,000, default 1,000. | [optional] 
**DisplayClaim** | Pointer to **NullableString** | null (default), email, name or preferred_username: one claim that is kept as text beside the user, marked as stated by the identity provider. It is never used to find or link an account. | [optional] 
**Enabled** | Pointer to **bool** | A JSON boolean. false: the token endpoint refuses every token of this issuer, and the tokens that agents hold for its users are ended. | [optional] 

## Methods

### NewCreateExternalUserIssuerRequest

`func NewCreateExternalUserIssuerRequest(name string, issuer string, audiences []string, scopes []string, ) *CreateExternalUserIssuerRequest`

NewCreateExternalUserIssuerRequest instantiates a new CreateExternalUserIssuerRequest object
This constructor will assign default values to properties that have it defined,
and makes sure properties required by API are set, but the set of arguments
will change when the set of required properties is changed

### NewCreateExternalUserIssuerRequestWithDefaults

`func NewCreateExternalUserIssuerRequestWithDefaults() *CreateExternalUserIssuerRequest`

NewCreateExternalUserIssuerRequestWithDefaults instantiates a new CreateExternalUserIssuerRequest object
This constructor will only assign default values to properties that have it defined,
but it doesn't guarantee that properties required by API are set

### GetName

`func (o *CreateExternalUserIssuerRequest) GetName() string`

GetName returns the Name field if non-nil, zero value otherwise.

### GetNameOk

`func (o *CreateExternalUserIssuerRequest) GetNameOk() (*string, bool)`

GetNameOk returns a tuple with the Name field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetName

`func (o *CreateExternalUserIssuerRequest) SetName(v string)`

SetName sets Name field to given value.


### GetIssuer

`func (o *CreateExternalUserIssuerRequest) GetIssuer() string`

GetIssuer returns the Issuer field if non-nil, zero value otherwise.

### GetIssuerOk

`func (o *CreateExternalUserIssuerRequest) GetIssuerOk() (*string, bool)`

GetIssuerOk returns a tuple with the Issuer field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetIssuer

`func (o *CreateExternalUserIssuerRequest) SetIssuer(v string)`

SetIssuer sets Issuer field to given value.


### GetJwks

`func (o *CreateExternalUserIssuerRequest) GetJwks() map[string]interface{}`

GetJwks returns the Jwks field if non-nil, zero value otherwise.

### GetJwksOk

`func (o *CreateExternalUserIssuerRequest) GetJwksOk() (*map[string]interface{}, bool)`

GetJwksOk returns a tuple with the Jwks field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetJwks

`func (o *CreateExternalUserIssuerRequest) SetJwks(v map[string]interface{})`

SetJwks sets Jwks field to given value.

### HasJwks

`func (o *CreateExternalUserIssuerRequest) HasJwks() bool`

HasJwks returns a boolean if a field has been set.

### SetJwksNil

`func (o *CreateExternalUserIssuerRequest) SetJwksNil(b bool)`

 SetJwksNil sets the value for Jwks to be an explicit nil

### UnsetJwks
`func (o *CreateExternalUserIssuerRequest) UnsetJwks()`

UnsetJwks ensures that no value is present for Jwks, not even an explicit nil
### GetJwksUri

`func (o *CreateExternalUserIssuerRequest) GetJwksUri() string`

GetJwksUri returns the JwksUri field if non-nil, zero value otherwise.

### GetJwksUriOk

`func (o *CreateExternalUserIssuerRequest) GetJwksUriOk() (*string, bool)`

GetJwksUriOk returns a tuple with the JwksUri field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetJwksUri

`func (o *CreateExternalUserIssuerRequest) SetJwksUri(v string)`

SetJwksUri sets JwksUri field to given value.

### HasJwksUri

`func (o *CreateExternalUserIssuerRequest) HasJwksUri() bool`

HasJwksUri returns a boolean if a field has been set.

### SetJwksUriNil

`func (o *CreateExternalUserIssuerRequest) SetJwksUriNil(b bool)`

 SetJwksUriNil sets the value for JwksUri to be an explicit nil

### UnsetJwksUri
`func (o *CreateExternalUserIssuerRequest) UnsetJwksUri()`

UnsetJwksUri ensures that no value is present for JwksUri, not even an explicit nil
### GetAudiences

`func (o *CreateExternalUserIssuerRequest) GetAudiences() []string`

GetAudiences returns the Audiences field if non-nil, zero value otherwise.

### GetAudiencesOk

`func (o *CreateExternalUserIssuerRequest) GetAudiencesOk() (*[]string, bool)`

GetAudiencesOk returns a tuple with the Audiences field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetAudiences

`func (o *CreateExternalUserIssuerRequest) SetAudiences(v []string)`

SetAudiences sets Audiences field to given value.


### GetAuthorizedParties

`func (o *CreateExternalUserIssuerRequest) GetAuthorizedParties() []string`

GetAuthorizedParties returns the AuthorizedParties field if non-nil, zero value otherwise.

### GetAuthorizedPartiesOk

`func (o *CreateExternalUserIssuerRequest) GetAuthorizedPartiesOk() (*[]string, bool)`

GetAuthorizedPartiesOk returns a tuple with the AuthorizedParties field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetAuthorizedParties

`func (o *CreateExternalUserIssuerRequest) SetAuthorizedParties(v []string)`

SetAuthorizedParties sets AuthorizedParties field to given value.

### HasAuthorizedParties

`func (o *CreateExternalUserIssuerRequest) HasAuthorizedParties() bool`

HasAuthorizedParties returns a boolean if a field has been set.

### GetRequiredClaims

`func (o *CreateExternalUserIssuerRequest) GetRequiredClaims() []CreateExternalUserIssuerRequestRequiredClaimsItem`

GetRequiredClaims returns the RequiredClaims field if non-nil, zero value otherwise.

### GetRequiredClaimsOk

`func (o *CreateExternalUserIssuerRequest) GetRequiredClaimsOk() (*[]CreateExternalUserIssuerRequestRequiredClaimsItem, bool)`

GetRequiredClaimsOk returns a tuple with the RequiredClaims field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetRequiredClaims

`func (o *CreateExternalUserIssuerRequest) SetRequiredClaims(v []CreateExternalUserIssuerRequestRequiredClaimsItem)`

SetRequiredClaims sets RequiredClaims field to given value.

### HasRequiredClaims

`func (o *CreateExternalUserIssuerRequest) HasRequiredClaims() bool`

HasRequiredClaims returns a boolean if a field has been set.

### GetAgentIds

`func (o *CreateExternalUserIssuerRequest) GetAgentIds() []string`

GetAgentIds returns the AgentIds field if non-nil, zero value otherwise.

### GetAgentIdsOk

`func (o *CreateExternalUserIssuerRequest) GetAgentIdsOk() (*[]string, bool)`

GetAgentIdsOk returns a tuple with the AgentIds field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetAgentIds

`func (o *CreateExternalUserIssuerRequest) SetAgentIds(v []string)`

SetAgentIds sets AgentIds field to given value.

### HasAgentIds

`func (o *CreateExternalUserIssuerRequest) HasAgentIds() bool`

HasAgentIds returns a boolean if a field has been set.

### GetScopes

`func (o *CreateExternalUserIssuerRequest) GetScopes() []string`

GetScopes returns the Scopes field if non-nil, zero value otherwise.

### GetScopesOk

`func (o *CreateExternalUserIssuerRequest) GetScopesOk() (*[]string, bool)`

GetScopesOk returns a tuple with the Scopes field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetScopes

`func (o *CreateExternalUserIssuerRequest) SetScopes(v []string)`

SetScopes sets Scopes field to given value.


### GetMaxTokenAgeSeconds

`func (o *CreateExternalUserIssuerRequest) GetMaxTokenAgeSeconds() int32`

GetMaxTokenAgeSeconds returns the MaxTokenAgeSeconds field if non-nil, zero value otherwise.

### GetMaxTokenAgeSecondsOk

`func (o *CreateExternalUserIssuerRequest) GetMaxTokenAgeSecondsOk() (*int32, bool)`

GetMaxTokenAgeSecondsOk returns a tuple with the MaxTokenAgeSeconds field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetMaxTokenAgeSeconds

`func (o *CreateExternalUserIssuerRequest) SetMaxTokenAgeSeconds(v int32)`

SetMaxTokenAgeSeconds sets MaxTokenAgeSeconds field to given value.

### HasMaxTokenAgeSeconds

`func (o *CreateExternalUserIssuerRequest) HasMaxTokenAgeSeconds() bool`

HasMaxTokenAgeSeconds returns a boolean if a field has been set.

### GetTokenLifetimeSeconds

`func (o *CreateExternalUserIssuerRequest) GetTokenLifetimeSeconds() int32`

GetTokenLifetimeSeconds returns the TokenLifetimeSeconds field if non-nil, zero value otherwise.

### GetTokenLifetimeSecondsOk

`func (o *CreateExternalUserIssuerRequest) GetTokenLifetimeSecondsOk() (*int32, bool)`

GetTokenLifetimeSecondsOk returns a tuple with the TokenLifetimeSeconds field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetTokenLifetimeSeconds

`func (o *CreateExternalUserIssuerRequest) SetTokenLifetimeSeconds(v int32)`

SetTokenLifetimeSeconds sets TokenLifetimeSeconds field to given value.

### HasTokenLifetimeSeconds

`func (o *CreateExternalUserIssuerRequest) HasTokenLifetimeSeconds() bool`

HasTokenLifetimeSeconds returns a boolean if a field has been set.

### GetMaxUsers

`func (o *CreateExternalUserIssuerRequest) GetMaxUsers() int32`

GetMaxUsers returns the MaxUsers field if non-nil, zero value otherwise.

### GetMaxUsersOk

`func (o *CreateExternalUserIssuerRequest) GetMaxUsersOk() (*int32, bool)`

GetMaxUsersOk returns a tuple with the MaxUsers field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetMaxUsers

`func (o *CreateExternalUserIssuerRequest) SetMaxUsers(v int32)`

SetMaxUsers sets MaxUsers field to given value.

### HasMaxUsers

`func (o *CreateExternalUserIssuerRequest) HasMaxUsers() bool`

HasMaxUsers returns a boolean if a field has been set.

### GetDisplayClaim

`func (o *CreateExternalUserIssuerRequest) GetDisplayClaim() string`

GetDisplayClaim returns the DisplayClaim field if non-nil, zero value otherwise.

### GetDisplayClaimOk

`func (o *CreateExternalUserIssuerRequest) GetDisplayClaimOk() (*string, bool)`

GetDisplayClaimOk returns a tuple with the DisplayClaim field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetDisplayClaim

`func (o *CreateExternalUserIssuerRequest) SetDisplayClaim(v string)`

SetDisplayClaim sets DisplayClaim field to given value.

### HasDisplayClaim

`func (o *CreateExternalUserIssuerRequest) HasDisplayClaim() bool`

HasDisplayClaim returns a boolean if a field has been set.

### SetDisplayClaimNil

`func (o *CreateExternalUserIssuerRequest) SetDisplayClaimNil(b bool)`

 SetDisplayClaimNil sets the value for DisplayClaim to be an explicit nil

### UnsetDisplayClaim
`func (o *CreateExternalUserIssuerRequest) UnsetDisplayClaim()`

UnsetDisplayClaim ensures that no value is present for DisplayClaim, not even an explicit nil
### GetEnabled

`func (o *CreateExternalUserIssuerRequest) GetEnabled() bool`

GetEnabled returns the Enabled field if non-nil, zero value otherwise.

### GetEnabledOk

`func (o *CreateExternalUserIssuerRequest) GetEnabledOk() (*bool, bool)`

GetEnabledOk returns a tuple with the Enabled field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetEnabled

`func (o *CreateExternalUserIssuerRequest) SetEnabled(v bool)`

SetEnabled sets Enabled field to given value.

### HasEnabled

`func (o *CreateExternalUserIssuerRequest) HasEnabled() bool`

HasEnabled returns a boolean if a field has been set.


[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


